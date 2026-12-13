//! The eleven org chart families against the chart's behaviour, through the commands a person's program runs. A drawing made before them (0.2.5's six positions, two of them
//! linked by a drop onto a superior, a picture and a name on the executive; `org_families/old-six-steps.json` made it with the 0.2.5 masters) opens with its shapes, links, picture and data,
//! and the chart's commands still work on it.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value, json};

use crate::native_common::Dir;
use crate::run;

/// A small PNG, `w` by `h` pixels, written to `dir` → its path.
fn png_file(dir: &Dir, name: &str, w: u32, h: u32) -> String {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&vec![180u8; (w * h * 4) as usize]).unwrap();
    dir.write(name, &out)
}

/// The drawing of 0.2.5's six positions (`org_families/old-six.diacraft`).
const OLD_SIX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/it/org_families/old-six.diacraft");

fn opened() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": OLD_SIX}));
    s
}

fn info(s: &mut Session, ids: &[u32]) -> Value {
    run(s, "orgchart.info", json!({"ids": ids}))
}

/// The middle of shape `id` on page 1, and its width, in drawing units.
fn pin(s: &mut Session, id: u32) -> (f64, f64) {
    let c = shape_corners(s.document().unwrap(), 1, id).unwrap();
    (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

fn width(s: &mut Session, id: u32) -> f64 {
    let c = shape_corners(s.document().unwrap(), 1, id).unwrap();
    c.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max) - c.iter().map(|p| p.0).fold(f64::INFINITY, f64::min)
}

#[test]
fn a_drawing_of_the_six_0_2_5_positions_opens_with_its_shapes_links_picture_and_data() {
    let mut s = opened();
    let answer = info(&mut s, &[1]);
    assert_eq!((answer["positions"].as_u64(), answer["links"].as_u64()), (Some(6), Some(2)), "{answer}");
    let executive = &answer["selected"][0];
    assert_eq!(executive["kind"], "Executive", "{answer}");
    assert_eq!(executive["picture"]["has"], true, "the picture is kept: {answer}");
    let data = run(&mut s, "shapedata.list", json!({"id": 1, "page": 1}));
    assert!(data.to_string().contains("Ann Lee"), "the name is kept: {data}");
    // The 0.2.5 executive keeps its own size: 2.2 by 1.0 inches.
    let wide = width(&mut s, 1);
    assert!((wide - 2.2).abs() < 1e-6, "{wide}");
}

#[test]
fn relayout_and_a_link_still_work_on_a_drawing_of_the_0_2_5_positions() {
    let mut s = opened();
    // The assistant (6) was dropped beside the chart: a root of its own.
    let laid = run(&mut s, "orgchart.relayout", json!({}));
    assert_eq!(laid["positions"].as_u64(), Some(6), "{laid}");
    // The assistant is linked to the executive (1) and the chart is laid out again: it moves under its new manager.
    let before = pin(&mut s, 6);
    let linked = run(&mut s, "orgchart.link", json!({"id": 6, "manager": 1}));
    assert_eq!(linked["manager"].as_u64(), Some(1), "{linked}");
    assert_ne!(pin(&mut s, 6), before, "the assistant moved into the chart");
    let answer = info(&mut s, &[6]);
    assert_eq!(
        (answer["links"].as_u64(), answer["selected"][0]["kind"].as_str(), answer["selected"][0]["manager"].as_u64()),
        (Some(3), Some("Assistant"), Some(1)),
        "{answer}"
    );
}

/// The identity of the drawing's master that shape `id` of page 1 is an instance of.
fn guid(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
    // Its `BaseID`: the `UniqueID` is a GUID of its own.
    master.raw.get("BaseID").unwrap_or_default().to_owned()
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn drop_at(s: &mut Session, master: &str, at: (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": at.0, "y": at.1}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A three-level chart of the Outline family on a US page: an executive, a manager dropped onto it, a position dropped onto the manager. → their `ID`s.
fn three_levels(s: &mut Session) -> [u32; 3] {
    run(s, "file.new", json!({"units": "us"}));
    let boss = drop_at(s, "orgchart.executive", (4.25, 9.5));
    let under_boss = pin(s, boss);
    let manager = drop_at(s, "orgchart.manager", under_boss);
    let under_manager = pin(s, manager);
    let report = drop_at(s, "orgchart.position", under_manager);
    run(s, "shapedata.set", json!({"id": manager, "row": "Name", "value": "Ann Lee"}));
    [boss, manager, report]
}

#[test]
fn a_position_dropped_onto_another_becomes_its_report_by_a_reporting_line_in_one_undo_step() {
    // On the group positions: the drop links and lays the chart out in the drop's own edit.
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let boss = drop_at(&mut s, "orgchart.executive", (4.0, 8.0));
    let steps = undo_steps(&s);
    let under_boss = pin(&mut s, boss);
    let manager = drop_at(&mut s, "orgchart.manager", under_boss);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    let answer = info(&mut s, &[manager]);
    assert_eq!((answer["links"].as_u64(), answer["selected"][0]["manager"].as_u64()), (Some(1), Some(u64::from(boss))), "{answer}");
    // A member's `ID` names its position: the group is the report, and a drop onto a member links the same.
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), manager).unwrap();
    assert_eq!(doc.shape(&at).unwrap().kind, diacraft_doc::ShapeType::Group, "a position is a group");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(info(&mut s, &[])["positions"].as_u64(), Some(1), "undo takes the report and its line away");
}

#[test]
fn a_new_drop_of_the_executive_in_a_0_2_5_drawing_takes_the_new_size_and_the_old_one_keeps_its_own() {
    let mut s = opened();
    let new = drop_at(&mut s, "orgchart.executive", (2.0, 2.0));
    // 1.625 by 0.875 in on a US page; the old executive keeps 2.2 by 1.0 in.
    assert!((width(&mut s, new) - 1.625).abs() < 1e-6, "{}", width(&mut s, new));
    assert!((width(&mut s, 1) - 2.2).abs() < 1e-6);
    assert_ne!(guid(&s, new), guid(&s, 1), "a new master copy beside the old one");
    assert_eq!(info(&mut s, &[])["positions"].as_u64(), Some(7));
}

/// Each change is an "Apply Style" step and then a "Layout" step: Apply Automatic Layouts to Shape Styles is checked by default (census).
#[test]
fn a_three_level_chart_changes_to_compact_and_back_keeping_its_data_links_and_places_in_a_style_and_a_layout_step_each() {
    let mut s = Session::isolated();
    let ids = three_levels(&mut s);
    let places: Vec<(f64, f64)> = ids.iter().map(|id| pin(&mut s, *id)).collect();
    let steps = undo_steps(&s);
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "compact"}));
    assert_eq!((answer["positions"].as_u64(), answer["changed"].as_u64(), answer["stood_in"].as_u64()), (Some(3), Some(3), Some(1)), "{answer}");
    assert_eq!(undo_steps(&s), steps + 2, "an Apply Style step and a Layout step");
    // Compact's series is 393 (0x189); its position stands in with its Staff card, the marker keeping the kind.
    for id in ids {
        assert!(guid(&s, id).starts_with("{D1AC0189-"), "{id}: {}", guid(&s, id));
    }
    let answer = info(&mut s, &ids);
    assert_eq!(answer["links"].as_u64(), Some(2), "{answer}");
    let kinds: Vec<&str> = answer["selected"].as_array().unwrap().iter().map(|p| p["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["Executive", "Manager", "Position"]);
    // The name the person gave is kept in the data and written on the card's name line.
    let data = run(&mut s, "shapedata.list", json!({"id": ids[1], "page": 1, "hidden": true}));
    assert!(data.to_string().contains("Ann Lee"), "{data}");
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), ids[1]).unwrap();
    let parts = diacraft_engine::draw::relayout::org_group::parts(doc, &at);
    let name = parts.name().expect("a Compact card has a name line");
    let words = diacraft_engine::draw::text_view(doc, 1, name.id).map(|v| v.chars).unwrap_or_default();
    assert_eq!(words, "Ann Lee");
    // And back: the masters, the data, the links and the places the layout gives the Outline family.
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "outline"}));
    assert_eq!(answer["changed"].as_u64(), Some(3), "{answer}");
    assert_eq!(undo_steps(&s), steps + 4);
    for id in ids {
        assert!(guid(&s, id).starts_with("{D1AC0008-"), "{id}: {}", guid(&s, id));
    }
    let answer = info(&mut s, &ids);
    let kinds: Vec<&str> = answer["selected"].as_array().unwrap().iter().map(|p| p["kind"].as_str().unwrap()).collect();
    assert_eq!((answer["links"].as_u64(), kinds), (Some(2), vec!["Executive", "Manager", "Position"]));
    for (id, was) in ids.iter().zip(&places) {
        let now = pin(&mut s, *id);
        assert!((now.0 - was.0).abs() < 1e-6 && (now.1 - was.1).abs() < 1e-6, "{id}: {now:?}, was {was:?}");
    }
    let data = run(&mut s, "shapedata.list", json!({"id": ids[1], "page": 1}));
    assert!(data.to_string().contains("Ann Lee"), "{data}");
    // Two Undos, the layout's and the style's, give the Compact chart back whole.
    run(&mut s, "edit.undo", json!({}));
    assert!(guid(&s, ids[0]).starts_with("{D1AC0008-"), "the layout's undo leaves the family");
    run(&mut s, "edit.undo", json!({}));
    assert!(guid(&s, ids[0]).starts_with("{D1AC0189-"));
}

#[test]
fn change_position_type_moves_a_position_to_its_familys_master_of_that_kind_and_a_member_names_it() {
    let mut s = Session::isolated();
    let [_, manager, _] = three_levels(&mut s);
    // A member's `ID` names its position: `orgchart.info` resolves it, while the menu belongs to the position itself.
    let member = {
        let doc = s.document().unwrap();
        let at = doc.find_shape(diacraft_doc::Owner::Page(1), manager).unwrap();
        diacraft_engine::draw::relayout::org_group::parts(doc, &at).looks().next().unwrap().id
    };
    assert_eq!(info(&mut s, &[member])["selected"][0]["position_id"].as_u64(), Some(u64::from(manager)), "the member names its position");
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.run_action", json!({"id": manager, "page": 1, "row": "Consultant"}));
    assert_ne!(answer["changed"], false, "{answer}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(info(&mut s, &[manager])["selected"][0]["kind"], "Consultant");
    let data = run(&mut s, "shapedata.list", json!({"id": manager, "page": 1}));
    assert!(data.to_string().contains("Ann Lee"), "{data}");
    assert_eq!(info(&mut s, &[])["links"].as_u64(), Some(2), "the links stay");
}

#[test]
fn a_change_of_family_or_kind_moves_a_positions_picture_to_the_new_frame_holds_it_on_a_vacancy_and_drops_it_on_compact() {
    let mut s = Session::isolated();
    let [boss, ..] = three_levels(&mut s);
    let dir = Dir::new();
    let file = png_file(&dir, "face.png", 40, 60);
    run(&mut s, "orgchart.picture_set", json!({"id": boss, "path": file}));
    // Placed: on the Round family's frame, and back on the Outline family's.
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!((answer["pictures_held"].as_u64(), answer["pictures_dropped"].as_u64()), (Some(0), Some(0)), "{answer}");
    assert_eq!(info(&mut s, &[boss])["selected"][0]["picture"]["has"], true);
    run(&mut s, "orgchart.change_family", json!({"family": "outline"}));
    assert_eq!(info(&mut s, &[boss])["selected"][0]["picture"]["has"], true);
    // Held: a Vacancy's frame has no size, so the picture is kept and drawn nowhere.
    run(&mut s, "shape.run_action", json!({"id": boss, "page": 1, "row": "Vacancy"}));
    assert_eq!(info(&mut s, &[boss])["selected"][0]["picture"]["has"], true, "kept on the Vacancy");
    run(&mut s, "shape.run_action", json!({"id": boss, "page": 1, "row": "Executive"}));
    assert_eq!(info(&mut s, &[boss])["selected"][0]["picture"]["has"], true, "and shown again on the Executive");
    // Dropped: a Compact card has no frame, and the answer says so.
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "compact"}));
    assert_eq!(answer["pictures_dropped"].as_u64(), Some(1), "{answer}");
    assert_eq!(info(&mut s, &[boss])["selected"][0]["picture"]["has"], false);
}

#[test]
fn a_change_of_family_to_the_one_a_position_has_keeps_its_picture_and_a_change_to_another_still_carries_it() {
    let mut s = Session::isolated();
    let [boss, ..] = three_levels(&mut s);
    let dir = Dir::new();
    let file = png_file(&dir, "face.png", 40, 60);
    run(&mut s, "orgchart.picture_set", json!({"id": boss, "path": file}));
    assert_eq!(info(&mut s, &[boss])["selected"][0]["picture"]["has"], true, "the picture is on the Executive");
    // The family the position already has changes no master: the picture stays, and the answer counts no change and no picture moved.
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "outline"}));
    assert_eq!(
        (answer["changed"].as_u64(), answer["pictures_held"].as_u64(), answer["pictures_dropped"].as_u64()),
        (Some(0), Some(0), Some(0)),
        "{answer}"
    );
    assert_eq!(info(&mut s, &[boss])["selected"][0]["picture"]["has"], true, "the picture stays on its own family");
    // A change to another family still carries the picture onto the new frame.
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!((answer["pictures_held"].as_u64(), answer["pictures_dropped"].as_u64()), (Some(0), Some(0)), "{answer}");
    assert_eq!(info(&mut s, &[boss])["selected"][0]["picture"]["has"], true, "the picture moves to the Round frame");
}

#[test]
fn a_style_applies_on_top_of_any_family_before_and_after_a_change_of_family() {
    let mut s = Session::isolated();
    let ids = three_levels(&mut s);
    // A family change after a style: the style is put on again over the new family.
    run(&mut s, "orgchart.change_style", json!({"style": "shell-locket"}));
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "spacious"}));
    assert_eq!(answer["style"], "shell-locket", "{answer}");
    assert_eq!(info(&mut s, &[])["style"], "shell-locket");
    for id in ids {
        assert!(guid(&s, id).starts_with("{D1AC0185-"), "{id}: a Spacious master");
    }
    // A style after a family change.
    run(&mut s, "orgchart.change_style", json!({"style": "kelp-clip"}));
    assert_eq!(info(&mut s, &[])["style"], "kelp-clip");
    run(&mut s, "orgchart.change_style", json!({"style": "default"}));
    assert_eq!(info(&mut s, &[])["style"], "default");
    for id in ids {
        assert!(guid(&s, id).starts_with("{D1AC0185-"), "{id}: still Spacious");
    }
}

// ---- the position's tree and its words after census CM9 (revised 2026-11-30) ----------------------------------------------------------------

/// The shape `id` of page 1.
fn shape_of(s: &Session, id: u32) -> diacraft_doc::Shape {
    let doc = s.document().unwrap();
    diacraft_doc::Shape::clone(doc.shape(&doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap()).unwrap())
}

/// The part a shape's own sheet names (`User.DiaCraftOrgPart`).
fn part_of(shape: &diacraft_doc::Shape) -> Option<String> {
    let row = shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "User")
        .flat_map(|s| s.rows.iter())
        .find(|r| r.name.as_deref() == Some(diacraft_engine::draw::relayout::org_group::PART_ROW))?;
    row.cells.iter().find(|(name, _)| name.as_str() == "Value").and_then(|(_, cell)| cell.value.as_ref()).map(|v| v.text().to_owned())
}

/// The cell `addr` of shape `id` of page 1 as it resolves: its formula's text and its value.
fn resolved(s: &Session, id: u32, addr: &diacraft_doc::CellAddr) -> (Option<String>, Option<diacraft_doc::Value>) {
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let found = diacraft_doc::Resolver::new(doc).resolve(&diacraft_doc::SheetRef::Shape(at), addr).unwrap_or_else(|| panic!("{id}: no {addr:?}"));
    let cell = found.value.cell.unwrap_or_else(|| panic!("{id}: {addr:?} holds no cell"));
    (cell.formula.text().map(str::to_owned), cell.value.clone())
}

fn number(s: &Session, id: u32, name: &str) -> f64 {
    resolved(s, id, &diacraft_doc::CellAddr::direct(name)).1.and_then(|v| v.number()).unwrap_or_else(|| panic!("{id}: {name} is no number"))
}

/// The formula of the `Value` of `Field` row 0 of shape `id`.
fn field_formula(s: &Session, id: u32) -> String {
    resolved(s, id, &diacraft_doc::CellAddr::in_row("Field", None, diacraft_doc::RowKey::Ix(0), "Value")).0.unwrap_or_default()
}

/// The words the fields of shape `id` show.
fn shown(s: &Session, id: u32) -> Vec<String> {
    diacraft_engine::draw::text_view(s.document().unwrap(), 1, id).unwrap().fields.into_iter().map(|f| f.text).collect()
}

/// An Outline position dropped on a new US page → the group's `ID`, the band's, the `name` member's and the frame's.
fn outline_position(s: &mut Session) -> [u32; 4] {
    run(s, "file.new", json!({"units": "us"}));
    let id = drop_at(s, "orgchart.position", (4.0, 5.0));
    let group = shape_of(s, id);
    let band = group.children.iter().next().unwrap();
    let name = band.children.iter().next().map_or(0, |m| m.id);
    let frame = group.children.iter().nth(1).unwrap().id;
    [id, band.id, name, frame]
}

/// A Round position: an Outline one moved to the Round family, so the test holds when a drop takes the page's family — → the group's `ID`, the band's,
/// the `name` member's and the frame's.
fn round_position(s: &mut Session) -> [u32; 4] {
    let [id, ..] = outline_position(s);
    run(s, "orgchart.change_family", json!({"family": "round"}));
    let group = shape_of(s, id);
    let band = group.children.iter().next().unwrap();
    let name = band.children.iter().next().map_or(0, |m| m.id);
    let frame = group.children.iter().nth(1).unwrap().id;
    [id, band.id, name, frame]
}

#[test]
fn a_dropped_outline_position_is_a_group_whose_band_holds_the_name_and_whose_frame_is_a_direct_member() {
    // Belt: the group holds two direct members, the band (a group, M4's member 1) and the frame (the picture's square); the band holds the name. Every member holds
    // `LockMoveX` and `LockMoveY` 1 (provisional).
    let mut s = Session::isolated();
    let [id, band, name, frame] = outline_position(&mut s);
    let group = shape_of(&s, id);
    let direct: Vec<(Option<String>, bool)> = group.children.iter().map(|m| (part_of(m), m.kind == diacraft_doc::ShapeType::Group)).collect();
    assert_eq!(direct, [(Some("look".to_owned()), true), (Some("frame".to_owned()), false)], "the band, a group, then the frame");
    let held: Vec<Option<String>> = shape_of(&s, band).children.iter().map(|m| part_of(m)).collect();
    assert_eq!(held, [Some("name".to_owned())], "the band holds the name member");
    for member in [band, name] {
        assert_eq!((number(&s, member, "LockMoveX"), number(&s, member, "LockMoveY")), (1.0, 1.0), "{member}");
    }
    // The picture member has no move lock.
    assert!(!locks_on(&s, frame).contains(&"LockMoveX") && !locks_on(&s, frame).contains(&"LockMoveY"));
    // The title is the group's own words, a field of its data; the name is the member's, the field of the group's `Prop.Name`.
    assert_eq!(field_formula(&s, id), "Prop.Title");
    assert_eq!(shown(&s, id), ["Title"]);
    let name_field = field_formula(&s, name);
    assert!(name_field.starts_with("Sheet.") && name_field.ends_with("!Prop.Name"), "{name_field}");
    assert_eq!(shown(&s, name), ["Name"]);
    // The name spans the card's width.
    assert!((width(&mut s, name) - width(&mut s, id)).abs() < 1e-9, "{} {}", width(&mut s, name), width(&mut s, id));
}

#[test]
fn hide_picture_widens_the_groups_words_to_the_whole_card_and_show_gives_the_block_back() {
    // Belt's numbers on a 1.625 by 0.875 in card: shown, TxtPinX 0.7448, TxtWidth 0.8802, TxtLocPinX 0; hidden, 0.8125, 1.625 and 0.8125. The
    // master holds the rule; the command writes the flag only. The master holds the flag at 1 (the owner's ruling of 2026-12-08): a card with no picture shows its
    // words across the card, and a picture inserted moves them beside it.
    let dir = Dir::new();
    let mut s = Session::isolated();
    let [id, _, name, _] = outline_position(&mut s);
    let block = |s: &Session| ["TxtPinX", "TxtWidth", "TxtLocPinX"].map(|n| number(s, id, n));
    let near = |a: [f64; 3], b: [f64; 3], within: f64| a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= within);
    let shown_block = [0.7448, 0.8802, 0.0];
    let wide_block = [0.8125, 1.625, 0.8125];
    assert!(near(block(&s), wide_block, 1e-9), "no picture: the words take the card: {:?}", block(&s));
    run(&mut s, "orgchart.picture_set", json!({"id": id, "path": png_file(&dir, "face.png", 40, 60)}));
    assert!(near(block(&s), shown_block, 1e-3), "inserting a picture moves the words beside it: {:?}", block(&s));
    run(&mut s, "orgchart.picture_hide", json!({"id": id}));
    assert!(near(block(&s), wide_block, 1e-9), "hidden: {:?}", block(&s));
    // The name member's words take the whole width of its own box too (provisional).
    assert!((number(&s, name, "TxtWidth") - number(&s, name, "Width")).abs() < 1e-9);
    run(&mut s, "orgchart.picture_hide", json!({"id": id, "hidden": false}));
    assert!(near(block(&s), shown_block, 1e-3), "shown again: {:?}", block(&s));
    run(&mut s, "orgchart.picture_delete", json!({"id": id}));
    assert!(near(block(&s), wide_block, 1e-9), "deleted: the words take the card again: {:?}", block(&s));
}

#[test]
fn a_name_given_in_shape_data_shows_on_the_name_member_in_the_same_step_and_one_undo_gives_it_back() {
    // One Shape Data edit changes the word on the nested member, one undo step. Needs the field refresh (revised 2026-11-30).
    let mut s = Session::isolated();
    let [id, _, name, _] = outline_position(&mut s);
    let steps = undo_steps(&s);
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Ann Lee"}));
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(shown(&s, name), ["Ann Lee"], "the name member shows the new name in the same step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, name), ["Name"]);
}

#[test]
fn a_move_of_a_member_alone_is_no_edit_and_the_groups_move_takes_its_members() {
    // A drag of the selected band left it in place and made no undo step. Needs the move lock (provisional).
    let mut s = Session::isolated();
    let [id, band, _, _] = outline_position(&mut s);
    let (steps, was) = (undo_steps(&s), pin(&mut s, band));
    let words = s.execute("shape.move", &json!({"ids": [band], "dx": 0.5, "dy": 0.25})).expect_err("the move is refused whole").to_string();
    assert!(words.contains("is locked against moving"), "{words}");
    assert_eq!((undo_steps(&s), pin(&mut s, band)), (steps, was), "the band stays and no step is made");
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
    let now = pin(&mut s, band);
    assert!((now.0 - was.0 - 0.5).abs() < 1e-9 && (now.1 - was.1).abs() < 1e-9, "the group's move takes the band: {now:?}, was {was:?}");
}

#[test]
fn a_change_to_compact_and_back_keeps_the_name_on_the_name_member_and_the_title_on_the_group() {
    let mut s = Session::isolated();
    let [id, ..] = outline_position(&mut s);
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Ann Lee"}));
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Title", "value": "Analyst"}));
    run(&mut s, "orgchart.change_family", json!({"family": "compact"}));
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let parts = diacraft_engine::draw::relayout::org_group::parts(doc, &at);
    let words = |member: &diacraft_engine::draw::relayout::org_group::Member| diacraft_engine::draw::text_view(doc, 1, member.id).unwrap().chars;
    assert_eq!((words(parts.name().unwrap()), words(parts.title().unwrap())), ("Ann Lee".to_owned(), "Analyst".to_owned()), "Compact's two lines");
    run(&mut s, "orgchart.change_family", json!({"family": "outline"}));
    let group = shape_of(&s, id);
    let name = group.children.iter().next().and_then(|band| band.children.iter().next()).map(|m| m.id).expect("the band's name member");
    assert_eq!(shown(&s, id), ["Analyst"], "the title on the group");
    assert_eq!(shown(&s, name), ["Ann Lee"], "the name on the name member");
}

// ---- the members after census CM11 (revised 2026-11-30) ---------------------------------------------------------

/// The 25 cells of the `Protection` section (the table).
const LOCKS: [&str; 25] = [
    "LockWidth",
    "LockHeight",
    "LockAspect",
    "LockMoveX",
    "LockMoveY",
    "LockBegin",
    "LockEnd",
    "LockRotate",
    "LockCrop",
    "LockVtxEdit",
    "LockTextEdit",
    "LockFormat",
    "LockGroup",
    "LockCalcWH",
    "LockSelect",
    "LockCustProp",
    "LockFromGroupFormat",
    "LockThemeColors",
    "LockThemeEffects",
    "LockThemeConnectors",
    "LockThemeFonts",
    "LockThemeIndex",
    "LockReplace",
    "LockVariation",
    "LockDelete",
];

/// The `Protection` cells of shape `id` on page `page` that are on (a cell the sheet does not hold, own or inherited, is off).
fn locks_on_page(s: &Session, page: u32, id: u32) -> Vec<&'static str> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap();
    let res = diacraft_doc::Resolver::new(doc);
    LOCKS
        .into_iter()
        .filter(|name| {
            res.resolve(&diacraft_doc::SheetRef::Shape(at.clone()), &diacraft_doc::CellAddr::direct(name))
                .and_then(|r| r.value.cell.and_then(|c| c.value.as_ref().and_then(|v| v.number())))
                .is_some_and(|n| n != 0.0)
        })
        .collect()
}

/// [`locks_on_page`] of page 1.
fn locks_on(s: &Session, id: u32) -> Vec<&'static str> {
    locks_on_page(s, 1, id)
}

#[test]
fn a_dropped_outline_positions_locks_are_the_references_on_the_band_and_the_picture_and_the_groups_own() {
    // The band cannot be resized, moved, rotated or deleted on its own and keeps its proportions; the picture member takes no typing and no formatting given to the
    // group and has no move lock; the group locks its grouping (DiaCraft's `LockCalcWH` beside it, ours: the card is no box of its members). The shapes inside the band keep their
    // move locks (provisional). The cells only: what DiaCraft enforces of them is the owner's table.
    let mut s = Session::isolated();
    let [id, band, name, frame] = outline_position(&mut s);
    assert_eq!(locks_on(&s, id), ["LockGroup", "LockCalcWH"], "the group");
    assert_eq!(locks_on(&s, band), ["LockWidth", "LockHeight", "LockAspect", "LockMoveX", "LockMoveY", "LockRotate", "LockDelete"], "the band");
    assert_eq!(locks_on(&s, frame), ["LockTextEdit", "LockFromGroupFormat"], "the picture member");
    // The name member locks its move and its rotation; the owner's ruling on Q48 (a) of 2026-12-07 unlocks its typing, so it holds no `LockTextEdit`.
    assert_eq!(locks_on(&s, name), ["LockMoveX", "LockMoveY", "LockRotate"], "the name member inside the band");
}

#[test]
fn a_dropped_round_positions_name_member_holds_the_same_three_locks_as_outlines() {
    // The same Protection cells on every family's name member (Outline is observed; the others provisional); no `LockTextEdit` (owner ruling Q48 (a), 2026-12-07).
    let mut s = Session::isolated();
    let [_, _, name, _] = round_position(&mut s);
    assert_eq!(locks_on(&s, name), ["LockMoveX", "LockMoveY", "LockRotate"], "the Round name member inside the band");
}

#[test]
fn the_round_picture_member_keeps_its_pin_while_hidden_where_the_outline_one_moves_to_the_left_edge() {
    // On Hide Coin's picture member keeps its pin (0.6731, 0.6731 in) and takes LocPinX 0; Outline's moves to PinX 0 and half the card's height.
    let mut s = Session::isolated();
    let [id, _, _, frame] = round_position(&mut s);
    // The master holds the flag at 1 (the owner's ruling of 2026-12-08): 0 shows the member's place, as Insert Picture writes it.
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "0"}));
    let place = |s: &Session| ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"].map(|n| number(s, frame, n));
    let shown = place(&s);
    assert!(shown[0] > 0.0 && shown[1] > 0.0, "{shown:?}");
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "1"}));
    let hidden = place(&s);
    assert_eq!((hidden[0], hidden[1]), (0.0, 0.0), "0 by 0: {hidden:?}");
    assert!((hidden[2] - shown[2]).abs() < 1e-9 && (hidden[3] - shown[3]).abs() < 1e-9, "the pin stays: {hidden:?}, was {shown:?}");
    assert!(hidden[4].abs() < 1e-9, "LocPinX 0: {hidden:?}");
    assert!((hidden[5] - shown[5]).abs() < 1e-9, "LocPinY kept: {hidden:?}, was {shown:?}");
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "0"}));
    assert_eq!(place(&s), shown, "back at its place");
}

#[test]
fn the_picture_member_draws_nothing_and_shrinks_to_nothing_at_the_cards_left_edge_while_the_flag_is_on() {
    // The picture member is there from the drop and draws no frame (its Geometry hidden in every state); its picture box is its own box; while the group's flag is 1
    // (Hide and Delete) it is 0 by 0 at `PinX` 0 and `PinY` half the card's height (0.4375 in on a 1.625 by 0.875 in card), and with the flag 0 it is back at its place.
    let mut s = Session::isolated();
    let [id, _, _, frame] = outline_position(&mut s);
    // The master holds the flag at 1 (the owner's ruling of 2026-12-08): 0 shows the member, as Insert Picture writes it.
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "0"}));
    let geometry = diacraft_doc::CellAddr {
        section: Some(diacraft_doc::SectionKey::new("Geometry", Some(0))),
        row: None,
        cell: diacraft_doc::CellName::new("NoShow"),
    };
    assert_eq!(resolved(&s, frame, &geometry).1.and_then(|v| v.number()), Some(1.0), "no frame is drawn");
    let shape = shape_of(&s, frame);
    assert_eq!(shape.kind, diacraft_doc::ShapeType::Shape, "a shape until it holds a picture");
    let (w, h) = (number(&s, frame, "Width"), number(&s, frame, "Height"));
    assert!(w > 0.0 && h > 0.0, "{w} {h}");
    let box_of = |s: &Session| ["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"].map(|n| number(s, frame, n));
    assert_eq!(box_of(&s), [0.0, 0.0, w, h], "the picture box is the member's own box");
    let place = |s: &Session| ["Width", "Height", "PinX", "PinY", "LocPinY"].map(|n| number(s, frame, n));
    let shown = place(&s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "1"}));
    let hidden = place(&s);
    let card = number(&s, id, "Height");
    assert!((card - 0.875).abs() < 1e-9, "{card}");
    for (got, want) in hidden.iter().zip([0.0, 0.0, 0.0, 0.4375, 0.0]) {
        assert!((got - want).abs() < 1e-9, "hidden: {hidden:?}");
    }
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftOrgPictureHidden", "formula": "0"}));
    assert_eq!(place(&s), shown, "back at its place");
}

// ---- the family of a chart, and of a dropped position (the owner's ruling of 2026-11-30 on Q38-B (b)) -------------------------------------------------

/// The family of the master shape `id` of page 1 is an instance of, by its identity's series (the families: Outline 8, Round 385, Compact 393).
fn family_by_guid(s: &Session, id: u32) -> &'static str {
    let guid = guid(s, id);
    [("{D1AC0008-", "outline"), ("{D1AC0181-", "round"), ("{D1AC0189-", "compact")]
        .into_iter()
        .find(|(series, _)| guid.starts_with(series))
        .map_or("other", |(_, family)| family)
}

/// `shape.drop` of `master` at `at` on page 1 → the answer.
fn drop_answer(s: &mut Session, master: &str, at: (f64, f64)) -> Value {
    run(s, "shape.drop", json!({"master": master, "page": 1, "x": at.0, "y": at.1}))
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The page's family by and whether the page holds a choice (`orgchart.info`'s `family` and `chosen`).
fn chart_family(s: &mut Session) -> (String, bool) {
    let answer = run(s, "orgchart.info", json!({"page": 1}));
    (
        answer["family"].as_str().unwrap_or_else(|| panic!("no family: {answer}")).to_owned(),
        answer["chosen"].as_bool().unwrap_or_else(|| panic!("no chosen: {answer}")),
    )
}

/// Writes the page's row `User.DiaCraftOrgFamily` (which the page holds already) as the text `value`.
fn write_row(s: &mut Session, value: &str) {
    run(s, "sheet.set_cell", json!({"page": 1, "cell": "User.DiaCraftOrgFamily", "formula": format!("\"{value}\"")}));
}

#[test]
fn a_round_position_dropped_on_an_empty_page_is_an_outline_position_and_one_undo_takes_it_away() {
    // Before any choice an empty page is Outline's, and the drop is one undo step.
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    assert_eq!(chart_family(&mut s), ("outline".to_owned(), false));
    let steps = undo_steps(&s);
    let answer = drop_answer(&mut s, "orgchart-round.position", (4.0, 5.0));
    assert_eq!(answer["family"], "outline", "the answer names the family taken: {answer}");
    let id = id_of(&answer);
    assert_eq!(family_by_guid(&s, id), "outline");
    assert_eq!(info(&mut s, &[id])["selected"][0]["kind"], "Position");
    // The Outline Position's size, 1.625 by 0.875 in.
    assert!((width(&mut s, id) - 1.625).abs() < 1e-6, "{}", width(&mut s, id));
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(info(&mut s, &[])["positions"].as_u64(), Some(0), "undo takes it away whole");
}

#[test]
fn after_round_is_chosen_on_an_empty_page_the_page_holds_the_row_and_drops_take_round() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let steps = undo_steps(&s);
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!((answer["family"].as_str(), answer["positions"].as_u64()), (Some("round"), Some(0)), "{answer}");
    assert_eq!(undo_steps(&s), steps + 1, "the row alone is one undo step");
    assert_eq!(chart_family(&mut s), ("round".to_owned(), true));
    assert_eq!(info(&mut s, &[])["positions"].as_u64(), Some(0), "no position is made");
    // A Round Position stays Round, and the answer names no family.
    let answer = drop_answer(&mut s, "orgchart-round.position", (2.0, 5.0));
    assert!(answer.get("family").is_none(), "{answer}");
    assert_eq!(family_by_guid(&s, id_of(&answer)), "round");
    // An Outline Executive becomes a Round Executive.
    let answer = drop_answer(&mut s, "orgchart.executive", (6.0, 5.0));
    assert_eq!(answer["family"], "round", "{answer}");
    let id = id_of(&answer);
    assert_eq!(family_by_guid(&s, id), "round");
    assert_eq!(info(&mut s, &[id])["selected"][0]["kind"], "Executive");
    // Undo gives back the drops, then the row.
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(chart_family(&mut s), ("outline".to_owned(), false));
}

#[test]
fn with_no_choice_a_page_of_round_positions_drops_round_and_a_page_of_mixed_families_drops_outline() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let first = drop_at(&mut s, "orgchart.position", (2.0, 8.0));
    run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!(family_by_guid(&s, first), "round");
    // A row that names no family is no choice: the family the page's positions share.
    write_row(&mut s, "no-such-family");
    assert_eq!(chart_family(&mut s), ("round".to_owned(), false));
    let answer = drop_answer(&mut s, "orgchart.position", (5.0, 8.0));
    assert_eq!((answer["family"].as_str(), family_by_guid(&s, id_of(&answer))), (Some("round"), "round"), "{answer}");
    // An Outline position beside them, by a choice of Outline; then a row of 40 characters is no choice either: the families are mixed, so Outline.
    write_row(&mut s, "outline");
    let answer = drop_answer(&mut s, "orgchart.position", (2.0, 4.0));
    assert!(answer.get("family").is_none(), "{answer}");
    assert_eq!(family_by_guid(&s, id_of(&answer)), "outline");
    write_row(&mut s, &"r".repeat(40));
    assert_eq!(chart_family(&mut s), ("outline".to_owned(), false));
    let answer = drop_answer(&mut s, "orgchart-round.position", (5.0, 4.0));
    assert_eq!((answer["family"].as_str(), family_by_guid(&s, id_of(&answer))), (Some("outline"), "outline"), "{answer}");
}

#[test]
fn a_compact_card_dropped_on_an_outline_or_a_round_page_stays_compact() {
    // Compact has no Change Style tile and none of the reference's org chart rows, so a drop leaves it alone.
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let answer = drop_answer(&mut s, "orgchart-compact.executive", (2.0, 8.0));
    assert!(answer.get("family").is_none(), "{answer}");
    assert_eq!(family_by_guid(&s, id_of(&answer)), "compact");
    run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    let answer = drop_answer(&mut s, "orgchart-compact.manager", (5.0, 2.0));
    assert!(answer.get("family").is_none(), "{answer}");
    assert_eq!(family_by_guid(&s, id_of(&answer)), "compact");
}

#[test]
fn a_round_position_dropped_inside_an_outline_manager_becomes_outline_and_its_report_in_one_undo_step() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let boss = drop_at(&mut s, "orgchart.executive", (4.25, 9.5));
    let steps = undo_steps(&s);
    let under_boss = pin(&mut s, boss);
    let answer = drop_answer(&mut s, "orgchart-round.position", under_boss);
    assert_eq!((answer["family"].as_str(), answer["reports_to"].as_u64()), (Some("outline"), Some(u64::from(boss))), "{answer}");
    let id = id_of(&answer);
    assert_eq!(family_by_guid(&s, id), "outline");
    assert_eq!(info(&mut s, &[id])["selected"][0]["manager"].as_u64(), Some(u64::from(boss)));
    assert_ne!(pin(&mut s, id), under_boss, "laid out under its manager");
    assert_eq!(undo_steps(&s), steps + 1, "drop, family, link and layout are one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(info(&mut s, &[])["positions"].as_u64(), Some(1));
}

#[test]
fn the_pages_family_survives_a_diacraft_and_a_vsdx_save_and_reopen() {
    let dir = Dir::new();
    for name in ["family.diacraft", "family.vsdx"] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "us"}));
        run(&mut s, "orgchart.change_family", json!({"family": "round"}));
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        assert_eq!(chart_family(&mut back), ("round".to_owned(), true), "{name}");
        let answer = drop_answer(&mut back, "orgchart.position", (4.0, 5.0));
        assert_eq!(family_by_guid(&back, id_of(&answer)), "round", "{name}");
    }
}

/// The owner's ruling on Q48 (a) of 2026-12-07: a text edit aimed at a dropped position's `name` member opens, since the member holds no
/// `LockTextEdit`; the group's own words, the title, open too, and the name through its data (`shapedata.set`) still shows. Outline and Round alike.
#[test]
fn a_text_edit_opens_on_the_name_member_and_the_title_on_the_group_is_editable() {
    for family in ["outline", "round"] {
        let mut s = Session::isolated();
        let [id, _, name, _] = if family == "outline" { outline_position(&mut s) } else { round_position(&mut s) };
        let doc = s.document().unwrap();
        assert_eq!(diacraft_engine::draw::text_edit_refusal(doc, 1, name), None, "{family}: the name member's text opens");
        assert_eq!(diacraft_engine::draw::text_edit_refusal(doc, 1, id), None, "{family}: the title on the group is editable");
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Ada"}));
        assert_eq!(shown(&s, name), ["Ada"], "{family}: the name follows its data");
    }
}

// ---- Change Style's Apply Automatic Layouts to Shape Styles (census) ----------------------------------------------------------------------

/// The name of the step Undo takes back next.
fn top_step(s: &Session) -> Option<String> {
    s.history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The middles of the shapes `ids` of page 1.
fn centres(s: &mut Session, ids: &[u32]) -> Vec<(f64, f64)> {
    ids.iter().map(|id| pin(s, *id)).collect()
}

fn same_places(now: &[(f64, f64)], was: &[(f64, f64)]) -> bool {
    now.len() == was.len() && now.iter().zip(was).all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6)
}

/// A three-level Outline chart whose report was moved by hand off the place the layout gives it: a layout puts it back, so it shows whether the chart was laid out.
fn moved_chart(s: &mut Session) -> [u32; 3] {
    let ids = three_levels(s);
    run(s, "shape.move", json!({"ids": [ids[2]], "dx": 1.5, "dy": -0.5}));
    ids
}

/// census, unchecked: the family changes, every position keeps its centre and the reporting lines stay, in one undo step, "Apply Style".
#[test]
fn change_family_without_layout_keeps_every_centre_and_the_links_in_one_apply_style_step() {
    let mut s = Session::isolated();
    let ids = moved_chart(&mut s);
    let was = centres(&mut s, &ids);
    let steps = undo_steps(&s);
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round", "layout": false}));
    assert_eq!((answer["changed"].as_u64(), answer["layout"].as_bool()), (Some(3), Some(false)), "{answer}");
    assert_eq!(answer["steps"], json!(["Apply Style"]), "{answer}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(top_step(&s).as_deref(), Some("Apply Style"));
    for id in ids {
        assert_eq!(family_by_guid(&s, id), "round", "{id}");
    }
    let now = centres(&mut s, &ids);
    assert!(same_places(&now, &was), "every position keeps its centre: {now:?}, was {was:?}");
    assert_ne!(width(&mut s, ids[0]), 0.0);
    let chart = info(&mut s, &ids);
    assert_eq!(chart["links"].as_u64(), Some(2), "the reporting lines stay: {chart}");
    let managers: Vec<Option<u64>> = chart["selected"].as_array().unwrap().iter().map(|p| p["manager"].as_u64()).collect();
    assert_eq!(managers, [None, Some(u64::from(ids[0])), Some(u64::from(ids[1]))], "{chart}");
    // One Undo gives the Outline chart back.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(family_by_guid(&s, ids[0]), "outline");
    assert!(same_places(&centres(&mut s, &ids), &was));
}

/// census, checked (the default): the family change is one step, "Apply Style", and the chart is laid out again as a second step, "Layout", on top. One
/// Undo takes the layout back and leaves the new family; a second takes the family back.
#[test]
fn change_family_with_layout_makes_an_apply_style_step_and_then_a_layout_step() {
    let mut s = Session::isolated();
    let ids = moved_chart(&mut s);
    let was = centres(&mut s, &ids);
    let steps = undo_steps(&s);
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!((answer["changed"].as_u64(), answer["layout"].as_bool()), (Some(3), Some(true)), "{answer}");
    assert_eq!(answer["steps"], json!(["Apply Style", "Layout"]), "{answer}");
    assert_eq!(undo_steps(&s), steps + 2, "two undo steps");
    assert_eq!(top_step(&s).as_deref(), Some("Layout"), "the layout is the top step");
    let laid = centres(&mut s, &ids);
    assert!(!same_places(&laid, &was), "the chart was laid out again: {laid:?}");
    assert_eq!(info(&mut s, &ids)["links"].as_u64(), Some(2), "the reporting lines stay");
    // Undo the layout: the Round chart with the centres it had.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(top_step(&s).as_deref(), Some("Apply Style"));
    for id in ids {
        assert_eq!(family_by_guid(&s, id), "round", "{id}: the family stays after the layout's undo");
    }
    assert!(same_places(&centres(&mut s, &ids), &was), "the centres before the layout");
    // Undo the style: the Outline chart.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(family_by_guid(&s, ids[0]), "outline");
    assert_eq!(undo_steps(&s), steps);
    // `layout: true` said in words is the same as the default.
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round", "layout": true}));
    assert_eq!(answer["steps"], json!(["Apply Style", "Layout"]), "{answer}");
}

/// A family the chart already has changes nothing, and so makes no step, with the layout asked for or not; `layout` must be true or false.
#[test]
fn change_family_to_the_family_it_has_makes_no_step_and_layout_must_be_true_or_false() {
    let mut s = Session::isolated();
    let ids = moved_chart(&mut s);
    run(&mut s, "orgchart.change_family", json!({"family": "round", "layout": false}));
    let (steps, was) = (undo_steps(&s), centres(&mut s, &ids));
    for layout in [true, false] {
        let answer = run(&mut s, "orgchart.change_family", json!({"family": "round", "layout": layout}));
        assert_eq!((answer["changed"].as_u64(), answer["steps"].clone()), (Some(0), json!([])), "{answer}");
        assert_eq!(undo_steps(&s), steps);
        assert!(same_places(&centres(&mut s, &ids), &was));
    }
    let refused = s.execute("orgchart.change_family", &json!({"family": "tab", "layout": "yes"})).unwrap_err().to_string();
    assert!(refused.contains("`layout` must be true or false"), "{refused}");
    assert_eq!(undo_steps(&s), steps, "nothing changed");
}

// ---- where a layout leaves the chart (census) ---------------------------------------------------------------

/// The three Belt positions at the census's own centres, joined by two reporting lines: an executive with a manager and a position as its two reports. → their `ID`s, the top first.
fn cm15_3(s: &mut Session) -> [u32; 3] {
    run(s, "file.new", json!({"units": "us"}));
    let top = drop_at(s, "orgchart.executive", (3.25, 5.375));
    let middle = drop_at(s, "orgchart.manager", (3.8125, 4.15));
    let bottom = drop_at(s, "orgchart.position", (3.8125, 3.05));
    for report in [middle, bottom] {
        run(s, "connector.add", json!({"from": {"id": top}, "to": {"id": report}}));
    }
    [top, middle, bottom]
}

/// Census: Change Style with its layout step keeps the top position's centre and places its two reports side by side under it, centred about that
/// centre. The reference's own report x values are not pinned: the spaces are DiaCraft's own.
#[test]
fn a_family_change_with_layout_keeps_the_root_positions_centre_and_sets_the_reports_under_it() {
    let mut s = Session::isolated();
    let ids = cm15_3(&mut s);
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!(answer["steps"], json!(["Apply Style", "Layout"]), "{answer}");
    let at = centres(&mut s, &ids);
    assert!(same_places(&at[..1], &[(3.25, 5.375)]), "the top position keeps its centre: {at:?}");
    assert!(at[1].1 < at[0].1 && at[2].1 < at[0].1, "the reports are below the top: {at:?}");
    assert!((at[1].1 - at[2].1).abs() < 1e-6, "the reports are on one row: {at:?}");
    let (left, right) = if at[1].0 < at[2].0 { (at[1], at[2]) } else { (at[2], at[1]) };
    assert!(left.0 < 3.25 && right.0 > 3.25, "one either side of the top's middle: {at:?}");
    assert!(((left.0 + right.0) / 2.0 - 3.25).abs() < 1e-6, "centred about the top's middle: {at:?}");
    assert_eq!(info(&mut s, &ids)["links"].as_u64(), Some(2), "the reporting lines stay");
}

/// Census: Re-Layout keeps the root position's centre, and puts the reports about it.
#[test]
fn re_layout_keeps_the_root_positions_centre() {
    let mut s = Session::isolated();
    let ids = cm15_3(&mut s);
    let top = centres(&mut s, &ids)[0];
    // A report out of line, above and left of the root, so that the diagram's corner is that report's and a layout that kept the corner would move the root.
    run(&mut s, "shape.move", json!({"ids": [ids[2]], "dx": -3.0, "dy": 3.0}));
    let answer = run(&mut s, "orgchart.relayout", json!({}));
    assert!(answer["moved"].as_u64().unwrap_or(0) > 0, "the layout put the report back: {answer}");
    let at = centres(&mut s, &ids);
    assert!(same_places(&at[..1], &[top]), "the root keeps its centre: {at:?}, was {top:?}");
    assert!(at[1].1 < at[0].1 && at[2].1 < at[0].1, "the reports are under it: {at:?}");
}

/// Stays for a diagram that is no org chart — its top-left corner stays where it was.
#[test]
fn a_diagram_that_is_no_org_chart_still_keeps_its_corner() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let shapes: Vec<u32> = [(2.0, 4.0), (5.0, 4.0), (8.0, 4.0)].into_iter().map(|(x, y)| drop_at(&mut s, "rectangle", (x, y))).collect();
    for pair in shapes.windows(2) {
        run(&mut s, "connector.add", json!({"from": {"id": pair[0]}, "to": {"id": pair[1]}}));
    }
    let corner = |s: &mut Session| {
        let (mut left, mut top) = (f64::INFINITY, f64::NEG_INFINITY);
        for id in &shapes {
            for (x, y) in shape_corners(s.document().unwrap(), 1, *id).unwrap() {
                left = left.min(x);
                top = top.max(y);
            }
        }
        (left, top)
    };
    let was = corner(&mut s);
    run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    let now = corner(&mut s);
    assert!(same_places(&[now], &[was]), "the corner of a diagram that is no org chart stays: {now:?}, was {was:?}");
}

/// The `ID`s of every shape of page 1, members counted.
fn all_ids(s: &Session) -> std::collections::BTreeSet<u32> {
    let doc = s.document().unwrap();
    let mut out = std::collections::BTreeSet::new();
    let mut stack: Vec<&std::sync::Arc<diacraft_doc::Shape>> = doc.page(1).unwrap().shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        out.insert(shape.id);
        stack.extend(shape.children.iter());
    }
    out
}

/// The members a change of family or of kind makes get `ID`s above the ones the session has given on the page (as `change.shape` gives them), not the ones it
/// gave and freed.
#[test]
fn a_change_of_family_or_kind_gives_new_members_ids_above_the_ones_the_session_gave() {
    for (change, params) in
        [("orgchart.change_family", json!({"family": "round", "layout": false})), ("shape.run_action", json!({"row": "Consultant", "page": 1}))]
    {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "us"}));
        let boss = drop_at(&mut s, "orgchart.executive", (4.0, 8.0));
        // Shapes up to 99 stay; those past it go, up to 110, so that the page's highest `ID` is below the ones the session has given.
        let mut gone = Vec::new();
        loop {
            let id = drop_at(&mut s, "rectangle", (1.0, 1.0));
            if id > 99 {
                gone.push(id);
            }
            if id >= 110 {
                break;
            }
        }
        run(&mut s, "shape.delete", json!({"ids": gone}));
        let before = all_ids(&s);
        let mut params = params.clone();
        if change == "shape.run_action" {
            params["id"] = json!(boss);
        }
        let answer = run(&mut s, change, params);
        let made: Vec<u32> = all_ids(&s).difference(&before).copied().collect();
        assert!(!made.is_empty(), "{change}: the change made new members: {answer}");
        assert!(made.iter().all(|id| *id > 110), "{change}: new members take `ID`s the session gave and freed: {made:?}");
        // And the next drop is above them: they were noted as given.
        let next = drop_at(&mut s, "rectangle", (2.0, 2.0));
        assert!(made.iter().all(|id| next > *id), "{change}: {next} after {made:?}");
    }
}

// ----: a name typed into a position is its Name data, and a change of style keeps it (census) -----------------------------------------------------

/// The words shape `id` of page `page` shows: its characters with the results of its fields in their places.
fn displayed_on(s: &Session, page: u32, id: u32) -> String {
    let view = diacraft_engine::draw::shown_text_view(s.document().unwrap(), page, id).unwrap();
    let mut fields = view.fields.iter().peekable();
    let mut out = String::new();
    for (i, c) in view.chars.chars().enumerate() {
        while let Some(field) = fields.next_if(|f| f.at <= i) {
            out.push_str(&field.text);
        }
        out.push(c);
    }
    fields.for_each(|f| out.push_str(&f.text));
    out
}

/// [`displayed_on`] of page 1.
fn displayed(s: &Session, id: u32) -> String {
    displayed_on(s, 1, id)
}

/// The value of the Shape Data row `row` of shape `id` on page `page`.
fn data_of_page(s: &mut Session, page: u32, id: u32, row: &str) -> String {
    let listed = run(s, "shapedata.list", json!({"id": id, "page": page}));
    let fields = listed["fields"].as_array().cloned().unwrap_or_default();
    fields.iter().find(|f| f["row"].as_str() == Some(row)).and_then(|f| f["value"].as_str()).unwrap_or_default().to_owned()
}

/// [`data_of_page`] of page 1.
fn data_of(s: &mut Session, id: u32, row: &str) -> String {
    data_of_page(s, 1, id, row)
}

/// The `name` and the `title` member of the position `id` (any family, at any depth).
fn name_and_title(s: &Session, id: u32) -> (Option<u32>, Option<u32>) {
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let parts = diacraft_engine::draw::relayout::org_group::parts(doc, &at);
    (parts.name().map(|m| m.id), parts.title().map(|m| m.id))
}

/// The shape that shows the name of the position `id`: its `name` member, else the position itself (a Staff card's one line).
fn name_home(s: &Session, id: u32) -> u32 {
    name_and_title(s, id).0.unwrap_or(id)
}

/// Types `name` into the shape `home` the two ways a person's text can arrive: the whole text replaced, and a range typed where a field stands (what the window sends).
const TYPINGS: [(&str, bool); 2] = [("the whole text replaced", false), ("typed at the front, as the window sends it", true)];

fn type_name(s: &mut Session, home: u32, name: &str, at_front: bool) {
    let mut params = json!({"id": home, "text": name});
    if at_front {
        params["start"] = json!(0);
        params["end"] = json!(0);
    }
    run(s, "shape.set_text", params);
}

#[test]
fn a_name_typed_on_a_positions_name_member_is_its_name_data_too_in_the_same_step() {
    for (how, at_front) in TYPINGS {
        let mut s = Session::isolated();
        let [id, _, name, _] = outline_position(&mut s);
        let (steps, was) = (undo_steps(&s), data_of(&mut s, id, "Name"));
        type_name(&mut s, name, "Ann Lee", at_front);
        assert_eq!(undo_steps(&s), steps + 1, "{how}: one undo step");
        assert_eq!(data_of(&mut s, id, "Name"), "Ann Lee", "{how}: the Shape Data Name is the typed words");
        assert_eq!(displayed(&s, name), "Ann Lee", "{how}: the name member shows the typed words alone");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!((data_of(&mut s, id, "Name"), displayed(&s, name)), (was.clone(), was), "{how}: one undo gives both back");
    }
}

#[test]
fn a_name_given_in_shape_data_shows_in_a_name_member_that_was_typed_on() {
    for (how, at_front) in TYPINGS {
        let mut s = Session::isolated();
        let [id, _, name, _] = outline_position(&mut s);
        type_name(&mut s, name, "Ann Lee", at_front);
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Bo Ng"}));
        assert_eq!(displayed(&s, name), "Bo Ng", "{how}: the data edit shows in the name member");
        assert_eq!(data_of(&mut s, id, "Name"), "Bo Ng", "{how}");
    }
}

#[test]
fn a_typed_name_stays_through_a_change_to_compact_to_another_family_and_back() {
    for (how, at_front) in TYPINGS {
        let mut s = Session::isolated();
        let [id, _, name, _] = outline_position(&mut s);
        type_name(&mut s, name, "Ann Lee", at_front);
        for family in ["compact", "round", "compact", "outline"] {
            run(&mut s, "orgchart.change_family", json!({"family": family}));
            assert_eq!(data_of(&mut s, id, "Name"), "Ann Lee", "{how}, {family}: the data");
            assert_eq!(displayed(&s, name_home(&s, id)), "Ann Lee", "{how}, {family}: the name shown");
        }
    }
}

#[test]
fn a_name_typed_on_a_compact_cards_line_is_its_name_data_and_a_data_edit_changes_the_line() {
    let mut s = Session::isolated();
    let [id, ..] = outline_position(&mut s);
    run(&mut s, "orgchart.change_family", json!({"family": "compact"}));
    let line = name_and_title(&s, id).0.expect("Compact's name line");
    let steps = undo_steps(&s);
    type_name(&mut s, line, "Cy Dee", false);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(data_of(&mut s, id, "Name"), "Cy Dee", "the typed line is the data");
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Eve Fox"}));
    assert_eq!(displayed(&s, line), "Eve Fox", "a data edit shows on the line");
    run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!(displayed(&s, name_home(&s, id)), "Eve Fox", "the new family's name member shows the data");
    assert_eq!(data_of(&mut s, id, "Name"), "Eve Fox");
}

#[test]
fn a_name_typed_on_a_staff_cards_line_stays_through_a_change_of_family() {
    for (how, at_front) in TYPINGS {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "us"}));
        let id = drop_at(&mut s, "orgchart.staff", (4.0, 5.0));
        assert_eq!(name_and_title(&s, id).0, None, "{how}: a Staff card's name is on the card itself");
        type_name(&mut s, id, "Fay Gee", at_front);
        assert_eq!(data_of(&mut s, id, "Name"), "Fay Gee", "{how}: the typed line is the data");
        for family in ["compact", "round", "outline"] {
            run(&mut s, "orgchart.change_family", json!({"family": family}));
            assert_eq!(data_of(&mut s, id, "Name"), "Fay Gee", "{how}, {family}: the data");
            assert_eq!(displayed(&s, name_home(&s, id)), "Fay Gee", "{how}, {family}: the name shown");
        }
    }
}

#[test]
fn a_style_change_of_a_linked_chart_is_two_undo_steps_and_one_undo_leaves_the_new_style_with_the_typed_name() {
    let mut s = Session::isolated();
    let ids = three_levels(&mut s);
    let name = name_home(&s, ids[1]);
    type_name(&mut s, name, "Bea Cho", false);
    let steps = undo_steps(&s);
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "compact"}));
    assert_eq!(answer["steps"], json!(["Apply Style", "Layout"]), "{answer}");
    assert_eq!(undo_steps(&s), steps + 2, "Apply Style and Layout");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(top_step(&s).as_deref(), Some("Apply Style"), "Undo Layout leaves Undo Apply Style offered");
    assert_eq!(
        (family_by_guid(&s, ids[1]), data_of(&mut s, ids[1], "Name")),
        ("compact", "Bea Cho".to_owned()),
        "the new style stands and the name is kept"
    );
    assert_eq!(displayed(&s, name_home(&s, ids[1])), "Bea Cho");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(
        (family_by_guid(&s, ids[1]), data_of(&mut s, ids[1], "Name")),
        ("outline", "Bea Cho".to_owned()),
        "the typed name comes back with the old style"
    );
}

// ----: a position's name opens for typing in every family that has a Position (owner ruling Q48 (a), 2026-12-07) ------------------------------------------

/// The ten families that have a Position master, by the master a drop names (Compact has none).
const POSITION_FAMILIES: [&str; 10] = [
    "orgchart.position",
    "orgchart-shaded.position",
    "orgchart-round.position",
    "orgchart-tab.position",
    "orgchart-stack.position",
    "orgchart-raised.position",
    "orgchart-spacious.position",
    "orgchart-side-bar.position",
    "orgchart-split.position",
    "orgchart-underline.position",
];

/// The position of a reopened drawing that holds one → its page's `ID`, the group's and the `name` member's (a save may number the shapes anew).
fn the_position(s: &Session) -> (u32, u32, u32) {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().find(|p| !p.background).expect("a page").id;
    let group = doc.page(page).expect("the page").shapes.iter().find(|sh| sh.kind == diacraft_doc::ShapeType::Group).expect("the position").id;
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), group).expect("the position is on the page");
    let name = diacraft_engine::draw::relayout::org_group::parts(doc, &at).name().expect("the name member").id;
    (page, group, name)
}

/// Whether the text of shape `id` on page `page` holds a field.
fn holds_a_field(s: &Session, page: u32, id: u32) -> bool {
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id).expect("the shape is on the page");
    doc.shape(&at).and_then(|shape| shape.text.as_ref()).is_some_and(|t| t.parts.iter().any(|p| matches!(p, diacraft_doc::TextPart::Fld { .. })))
}

#[test]
fn a_name_typed_on_a_positions_name_member_is_its_name_data_in_one_step_in_all_ten_families() {
    for master in POSITION_FAMILIES {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "us"}));
        let id = drop_at(&mut s, master, (4.0, 5.0));
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Ana"}));
        let name = {
            let doc = s.document().unwrap();
            let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
            diacraft_engine::draw::relayout::org_group::parts(doc, &at).name().unwrap_or_else(|| panic!("{master}: a name member")).id
        };
        assert_eq!(displayed(&s, name), "Ana", "{master}: the data edit shows on the name line");
        // The lock is off the name and the member keeps its move and rotation locks (owner ruling Q48 (a), 2026-12-07).
        assert_eq!(locks_on(&s, name), ["LockMoveX", "LockMoveY", "LockRotate"], "{master}: the name member's locks");
        let doc = s.document().unwrap();
        assert_eq!(diacraft_engine::draw::text_edit_refusal(doc, 1, name), None, "{master}: typing opens on the name member");
        let steps = undo_steps(&s);
        type_name(&mut s, name, "Rui", false);
        assert_eq!(undo_steps(&s), steps + 1, "{master}: one undo step");
        assert_eq!(data_of(&mut s, id, "Name"), "Rui", "{master}: the Shape Data Name is the typed words");
        assert_eq!(displayed(&s, name), "Rui", "{master}: the name member shows the typed words");
        assert!(holds_a_field(&s, 1, name), "{master}: the name line keeps its field");
        assert_eq!(shown(&s, name), ["Rui"], "{master}: the field shows the typed words");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!((data_of(&mut s, id, "Name"), displayed(&s, name)), ("Ana".to_owned(), "Ana".to_owned()), "{master}: one undo gives both back");
    }
}

#[test]
fn a_typed_name_and_an_unlocked_name_member_are_kept_by_a_vsdx_an_odg_and_a_diacraft_save() {
    let dir = Dir::new();
    for ext in ["vsdx", "odg", "diacraft"] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "us"}));
        let id = drop_at(&mut s, "orgchart.position", (4.0, 5.0));
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": "Ana"}));
        let name = {
            let doc = s.document().unwrap();
            let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
            diacraft_engine::draw::relayout::org_group::parts(doc, &at).name().expect("the name member").id
        };
        type_name(&mut s, name, "Rui", false);
        let path = dir.path(&format!("typed.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        let (page, group, name) = the_position(&back);
        assert_eq!(locks_on_page(&back, page, name), ["LockMoveX", "LockMoveY", "LockRotate"], "{ext}: no LockTextEdit on the name member");
        assert_eq!(data_of_page(&mut back, page, group, "Name"), "Rui", "{ext}: the Name data");
        assert_eq!(displayed_on(&back, page, name), "Rui", "{ext}: the name line shows the typed words");
    }
}

// ----: a title typed into a position is its Title data, and a change of style keeps it (the same rule as the name) -------------------------------

/// The shape that shows the title of the position `id`: its `title` member (Compact's line), else the position itself (the group's own words).
fn title_home(s: &Session, id: u32) -> u32 {
    name_and_title(s, id).1.unwrap_or(id)
}

#[test]
fn a_title_typed_on_a_positions_group_is_its_title_data_too_in_the_same_step() {
    for (how, at_front) in TYPINGS {
        let mut s = Session::isolated();
        let [id, ..] = outline_position(&mut s);
        let (steps, was) = (undo_steps(&s), data_of(&mut s, id, "Title"));
        type_name(&mut s, id, "Chief Officer", at_front);
        assert_eq!(undo_steps(&s), steps + 1, "{how}: one undo step");
        assert_eq!(data_of(&mut s, id, "Title"), "Chief Officer", "{how}: the Shape Data Title is the typed words");
        assert_eq!(displayed(&s, id), "Chief Officer", "{how}: the group shows the typed words alone");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!((data_of(&mut s, id, "Title"), displayed(&s, id)), (was.clone(), was), "{how}: one undo gives both back");
    }
}

#[test]
fn a_title_given_in_shape_data_shows_in_a_group_that_was_typed_on() {
    for (how, at_front) in TYPINGS {
        let mut s = Session::isolated();
        let [id, ..] = outline_position(&mut s);
        type_name(&mut s, id, "Chief Officer", at_front);
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Title", "value": "Head"}));
        assert_eq!(displayed(&s, id), "Head", "{how}: the data edit shows in the title");
        assert_eq!(data_of(&mut s, id, "Title"), "Head", "{how}");
    }
}

#[test]
fn a_typed_title_stays_through_a_change_to_compact_to_another_family_and_back() {
    for (how, at_front) in TYPINGS {
        let mut s = Session::isolated();
        let [id, ..] = outline_position(&mut s);
        type_name(&mut s, id, "Chief Officer", at_front);
        for family in ["compact", "round", "compact", "outline"] {
            run(&mut s, "orgchart.change_family", json!({"family": family}));
            assert_eq!(data_of(&mut s, id, "Title"), "Chief Officer", "{how}, {family}: the data");
            assert_eq!(displayed(&s, title_home(&s, id)), "Chief Officer", "{how}, {family}: the title shown");
        }
    }
}

#[test]
fn a_typed_name_and_a_typed_title_both_stay_through_a_change_to_compact() {
    let mut s = Session::isolated();
    let [id, _, name, _] = outline_position(&mut s);
    type_name(&mut s, name, "Ann Lee", false);
    type_name(&mut s, id, "Chief Officer", true);
    run(&mut s, "orgchart.change_family", json!({"family": "compact"}));
    assert_eq!((data_of(&mut s, id, "Name"), data_of(&mut s, id, "Title")), ("Ann Lee".to_owned(), "Chief Officer".to_owned()));
    assert_eq!((displayed(&s, name_home(&s, id)), displayed(&s, title_home(&s, id))), ("Ann Lee".to_owned(), "Chief Officer".to_owned()));
}

#[test]
fn a_title_typed_on_a_compact_cards_line_is_its_title_data_and_a_data_edit_changes_the_line() {
    let mut s = Session::isolated();
    let [id, ..] = outline_position(&mut s);
    run(&mut s, "orgchart.change_family", json!({"family": "compact"}));
    let line = name_and_title(&s, id).1.expect("Compact's title line");
    let steps = undo_steps(&s);
    type_name(&mut s, line, "Head of Sales", false);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(data_of(&mut s, id, "Title"), "Head of Sales", "the typed line is the data");
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Title", "value": "Analyst"}));
    assert_eq!(displayed(&s, line), "Analyst", "a data edit shows on the line");
    run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!(displayed(&s, title_home(&s, id)), "Analyst", "the new family's title shows the data");
    assert_eq!(data_of(&mut s, id, "Title"), "Analyst");
}

#[test]
fn a_compact_title_line_that_shows_the_kind_for_want_of_a_title_writes_nothing_to_the_data() {
    let mut s = Session::isolated();
    let [id, ..] = outline_position(&mut s);
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Title", "value": ""}));
    for family in ["compact", "round", "compact"] {
        run(&mut s, "orgchart.change_family", json!({"family": family}));
        assert_eq!(data_of(&mut s, id, "Title"), "", "{family}: no title typed, none made");
    }
}
