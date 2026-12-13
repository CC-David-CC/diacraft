//! The findings of the first CodeRabbit pass of 0.2.6 on the engine's container, swimlane and drop code (`s1-00` of the triage record). Each test names its finding. The
//! lengths are paper inches on a page of the default scale, where they are the cells' own.

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::container::title_member;
use serde_json::{Value as Json, json};

use crate::container::{add_container, ties};
use crate::edit::{doc, drop_shape, id_of, num};
use crate::odg_build::Dir;
use crate::swimlane::{codes, ids, made, structure, user_text};
use crate::{blank_session, check_session, run, snapshot};

// ---- helpers ------------------------------------------------------------------------------------------------------------------------------------------------

/// Writes a cell of the shape `id` (a member of a group too) of page 1, as a file would hold it: `sheet.set_cell` adds no `User` row.
fn put(s: &mut Session, id: u32, addr: &CellAddr, cell: Cell) {
    s.edit("test: put", |d| {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")));
        d.counted_mut(&at).unwrap().set_cell(addr, cell).unwrap();
        Ok(())
    })
    .unwrap();
}

fn user_addr(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

fn char_colour() -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")
}

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn text_row(text: &str) -> Cell {
    Cell::with_formula(&format!("\"{text}\""), Some(Value::from_text(text)))
}

/// The cell `addr` of the shape `id` as the shape holds it or inherits it: its formula (if any) and its value's text.
fn cell_of(d: &Document, id: u32, addr: &CellAddr) -> (Option<String>, Option<String>) {
    let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")));
    let found = Resolver::new(d).resolve(&at, addr);
    let formula = found.as_ref().and_then(|f| f.formula.cell.and_then(|c| c.formula.text().map(str::to_owned)));
    let value = found.as_ref().and_then(|f| f.value.cell.and_then(|c| c.value.as_ref().map(|v| v.text().to_owned())));
    (formula, value)
}

fn value_of(d: &Document, id: u32, addr: &CellAddr) -> Option<String> {
    cell_of(d, id, addr).1
}

fn colour_of(d: &Document, id: u32, addr: &CellAddr) -> Option<String> {
    value_of(d, id, addr).map(|v| v.to_ascii_lowercase())
}

fn number_row(d: &Document, id: u32, row: &str) -> f64 {
    value_of(d, id, &user_addr(row)).and_then(|v| v.parse().ok()).unwrap_or_else(|| panic!("shape {id} has no number in User.{row}"))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn frame_of(r: &Json) -> u32 {
    u32::try_from(r["frame"].as_u64().unwrap()).unwrap()
}

/// The paper-inch length of a flowchart lane's title strip, 10 mm.
const LANE_STRIP: f64 = 10.0 / 25.4;

// ---- #15: a lane insert styles the new lane alone -------------------------------------------------------------------------------------------------------------

/// A person's own colour, fill and strip on a lane and a title colour on the frame, which a later insert must leave alone.
fn paint(s: &mut Session, frame: u32, lane: u32) {
    put(s, lane, &char_colour(), constant("#FF0000"));
    put(s, lane, &CellAddr::direct("FillForegnd"), constant("#00FF00"));
    put(s, lane, &user_addr("DiaCraftContainerBand"), constant("0.5").with_unit("IN"));
    put(s, frame, &CellAddr::direct("FillForegnd"), constant("#123456"));
}

fn assert_painted(s: &Session, frame: u32, lane: u32, after: &str) {
    let d = doc(s);
    assert_eq!(colour_of(d, lane, &char_colour()).as_deref(), Some("#ff0000"), "{after}: lane {lane} lost its label colour");
    assert_eq!(colour_of(d, lane, &CellAddr::direct("FillForegnd")).as_deref(), Some("#00ff00"), "{after}: lane {lane} lost its fill");
    assert!(near(number_row(d, lane, "DiaCraftContainerBand"), 0.5), "{after}: lane {lane} lost its strip");
    assert_eq!(colour_of(d, frame, &CellAddr::direct("FillForegnd")).as_deref(), Some("#123456"), "{after}: frame {frame} lost its fill");
}

#[test]
fn inserting_a_lane_leaves_the_frame_and_the_other_lanes_as_they_are() {
    // s1-00 #15 (a lane added to a styled structure takes its look; nothing else of it does).
    let (mut s, r) = made("horizontal");
    let (frame, lanes) = (frame_of(&r), ids(&r["lanes"]));
    paint(&mut s, frame, lanes[0]);
    let new = id_of(&run(&mut s, "swimlane.insert", json!({"lane": lanes[1]})));
    assert_painted(&s, frame, lanes[0], "swimlane.insert");
    // The new lane takes the look: its strip filled, a white label, the style's edge line and the lane look's row.
    let d = doc(&s);
    assert_eq!(user_text(d, new, "DiaCraftContainerStyle"), "cff-lane");
    assert_eq!(colour_of(d, new, &char_colour()).as_deref(), Some("#ffffff"), "the new lane's label is white");
    assert_eq!(colour_of(d, new, &CellAddr::direct("LineColor")).as_deref(), Some("#0c445e"), "the new lane takes the edge line");
    assert!(near(num(d, new, "FillPattern"), 1.0), "the new lane fills its strip");
    check_session(&s).unwrap();
    // One step, which the undo takes back whole.
    run(&mut s, "edit.undo", json!({}));
    assert_painted(&s, frame, lanes[0], "undo");
}

#[test]
fn inserting_a_separator_leaves_the_frame_and_the_lanes_as_they_are() {
    // s1-00 #15: a separator splits a phase; no lane is restyled. With no phases, the first separator makes their list, which takes the inside's fill.
    let (mut s, r) = made("horizontal");
    let (frame, lanes) = (frame_of(&r), ids(&r["lanes"]));
    paint(&mut s, frame, lanes[0]);
    run(&mut s, "swimlane.insert_phase", json!({"phase": r["phases"][0]}));
    assert_painted(&s, frame, lanes[0], "swimlane.insert_phase");

    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "lanes": 2, "style": "fill-1"}));
    let (frame, lanes) = (frame_of(&r), ids(&r["lanes"]));
    paint(&mut s, frame, lanes[0]);
    let made = run(&mut s, "swimlane.insert_phase", json!({}));
    assert_painted(&s, frame, lanes[0], "the first separator");
    let list = u32::try_from(structure(&mut s)["phase_list"].as_u64().unwrap()).unwrap();
    assert_eq!(
        colour_of(doc(&s), list, &CellAddr::direct("FillForegnd")).as_deref(),
        Some("#7098aa"),
        "{made}: the new list of phases takes the inside's fill"
    );
    assert!(near(num(doc(&s), list, "FillPattern"), 1.0));
}

// ---- #14: a dropped structure's strip keeps its length ---------------------------------------------------------------------------------------------------------

#[test]
fn a_lane_inserted_into_a_dropped_swimlane_keeps_the_strips_length() {
    // s1-00 #14 (`drop_scale::built_in_fit`): a structure dropped on a 1:4 page is drawn at the master's own inches, its strip 10 mm of them.
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": 4.0}));
    let dropped = run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane", "stencil": "cross-functional", "page": 1, "x": 4.0, "y": 5.0}));
    let first = id_of(&dropped);
    let after_drop = number_row(doc(&s), first, "DiaCraftContainerBand");
    assert!(near(after_drop, LANE_STRIP), "the dropped lane's strip is the master's own: {after_drop} in");
    let new = id_of(&run(&mut s, "swimlane.insert", json!({"lane": first})));
    let d = doc(&s);
    for lane in [first, new] {
        let strip = number_row(d, lane, "DiaCraftContainerBand");
        assert!(near(strip, LANE_STRIP), "lane {lane} after the insert: {strip} in");
    }
}

// ---- #4: a plain list takes containers one after another -------------------------------------------------------------------------------------------------------

/// A rectangle typed `List` that holds nothing: a list nothing lays out.
fn plain_list(s: &mut Session) -> u32 {
    let list = drop_shape(s, "rectangle", 2.0, 8.0);
    put(s, list, &user_addr("msvStructureType"), text_row("List"));
    list
}

#[test]
fn a_plain_list_takes_a_second_typed_container_and_stays_a_plain_list() {
    // s1-00 #4: a list a call puts containers in does not turn into a list of lanes.
    let mut s = blank_session();
    let list = plain_list(&mut s);
    let a = add_container(&mut s, json!({"x": 2.0, "y": 3.0, "width": 1.5, "height": 1.0}));
    let b = add_container(&mut s, json!({"x": 5.0, "y": 3.0, "width": 1.5, "height": 1.0}));
    let first = run(&mut s, "container.add_member", json!({"ids": [a], "container": list}));
    assert_eq!(first["joined"], json!([{"shape": a, "container": list}]));
    let second = s.execute("container.add_member", &json!({"ids": [b], "container": list}));
    assert_eq!(second.map(|r| r["joined"].clone()).map_err(|e| e.to_string()), Ok(json!([{"shape": b, "container": list}])));
    assert_eq!(codes(doc(&s), list).get(&2), Some(&vec![a, b]), "{}", ties(doc(&s), list));
    assert_eq!(run(&mut s, "list.info", json!({"id": list}))["kind"], json!("other"));
    assert_eq!(run(&mut s, "swimlane.info", json!({}))["structures"], json!([]), "it is no structure of swimlanes");
    check_session(&s).unwrap();
    // A saved and opened drawing reads the same list, and takes a third.
    let dir = Dir::new();
    let path = dir.path("plain.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    assert_eq!(run(&mut back, "list.info", json!({"id": list}))["kind"], json!("other"));
    let c = add_container(&mut back, json!({"x": 7.0, "y": 3.0, "width": 1.0, "height": 1.0}));
    assert_eq!(run(&mut back, "container.add_member", json!({"ids": [c], "container": list}))["joined"], json!([{"shape": c, "container": list}]));
}

// ---- #9: Margins passes over a lane on a locked layer ----------------------------------------------------------------------------------------------------------

#[test]
fn margins_of_a_frame_pass_over_a_lane_on_a_locked_layer() {
    // s1-00 #9: the registry checks the shapes named; a lane the frame reaches is passed over, and noted.
    let (mut s, r) = made("horizontal");
    let (frame, lanes) = (frame_of(&r), ids(&r["lanes"]));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [lanes[0]], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let rows = |d: &Document, id: u32| cell_of(d, id, &user_addr("msvSDContainerMargin"));
    let (kept, other) = (rows(doc(&s), lanes[0]), rows(doc(&s), lanes[1]));
    let out = run(&mut s, "container.margin", json!({"ids": [frame], "margin": 0.5}));
    assert_eq!(rows(doc(&s), lanes[0]), kept, "the locked lane keeps its cells: {out}");
    assert_ne!(rows(doc(&s), lanes[1]), other, "the other lane takes the margin");
    let notes = out["notes"].to_string();
    assert!(notes.contains(&format!("container {} is on layer", lanes[0])) && notes.contains("Frozen") && notes.contains("locked"), "{out}");
    check_session(&s).unwrap();
}

// ---- #7: the heading side it already has -------------------------------------------------------------------------------------------------------------------------

/// A container of the style `style`, and the member of its group (the container itself for an older style) whose fill a person changes.
fn styled_container(s: &mut Session, style: &str) -> (u32, u32) {
    let c = add_container(s, json!({"style": style, "x": 4.0, "y": 5.0, "width": 3.0, "height": 2.0, "heading": "Stage"}));
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), c).unwrap();
    let part = d.shape(&at).unwrap().children.get(0).map_or(c, |m| m.id);
    (c, part)
}

#[test]
fn choosing_the_heading_side_a_container_has_changes_nothing() {
    // s1-00 #7: `side=top` on a container whose heading is at the top draws nothing again, keeps a person's fill and makes no undo step; for a design and for an older style.
    for style in ["marsh-header", "tint"] {
        let mut s = blank_session();
        let (c, part) = styled_container(&mut s, style);
        put(&mut s, part, &CellAddr::direct("FillForegnd"), constant("#00FF00"));
        let before = snapshot(&s);
        let out = run(&mut s, "container.heading", json!({"ids": [c], "side": "top"}));
        // The journal records every command; the drawing, its history and its revision stay.
        let after = snapshot(&s);
        assert_eq!((&after.document, after.undo_steps, after.revision), (&before.document, before.undo_steps, before.revision), "{style}: {out}");
        assert_eq!(colour_of(doc(&s), part, &CellAddr::direct("FillForegnd")).as_deref(), Some("#00ff00"), "{style}");
        // The other side still turns it.
        run(&mut s, "container.heading", json!({"ids": [c], "side": "bottom"}));
        assert_ne!(snapshot(&s).document, before.document, "{style}: the other side is a change");
    }
}

// ---- #3, #10: a person's formula survives a change of design -----------------------------------------------------------------------------------------------------

/// A container of the design `marsh-header` and its title member.
fn designed(s: &mut Session) -> (u32, u32) {
    let c = add_container(s, json!({"style": "marsh-header", "x": 4.0, "y": 5.0, "width": 3.0, "height": 2.0, "heading": "Stage"}));
    let title = title_member(doc(s), 1, c).expect("a design has a title member");
    (c, title)
}

fn rgb_formula(hex: &str) -> String {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
    format!("RGB({},{},{})", (n >> 16) & 255, (n >> 8) & 255, n & 255)
}

#[test]
fn a_title_colour_formula_that_gives_the_designs_ink_is_kept_by_another_design() {
    // s1-00 #3 (a colour a person chose stays). The design writes its ink as a constant, so a formula is the person's, saved value or none.
    for saved in [true, false] {
        let mut s = blank_session();
        let (c, title) = designed(&mut s);
        let ink = value_of(doc(&s), title, &char_colour()).expect("the design's ink");
        let formula = rgb_formula(&ink);
        put(&mut s, title, &char_colour(), Cell::with_formula(&formula, saved.then(|| Value::from_text(&ink))));
        run(&mut s, "container.style", json!({"ids": [c], "style": "reed-sleeve"}));
        let title = title_member(doc(&s), 1, c).unwrap();
        assert_eq!(cell_of(doc(&s), title, &char_colour()).0.as_deref(), Some(formula.as_str()), "saved value {saved}");
    }
}

#[test]
fn a_margin_formula_equal_to_the_designs_padding_is_kept_by_another_design() {
    // s1-00 #10: the padding the design writes is a constant; a formula of the same length is the person's.
    let mut s = blank_session();
    let (c, title) = designed(&mut s);
    let mut want = Vec::new();
    for name in ["LeftMargin", "TopMargin"] {
        let addr = CellAddr::direct(name);
        let value = value_of(doc(&s), title, &addr).expect("the design's margin");
        let formula = format!("{value} IN");
        put(&mut s, title, &addr, Cell::with_formula(&formula, Some(Value::from_text(&value))).with_unit("PT"));
        want.push((addr, formula));
    }
    run(&mut s, "container.style", json!({"ids": [c], "style": "reed-sleeve"}));
    let title = title_member(doc(&s), 1, c).unwrap();
    for (addr, formula) in want {
        assert_eq!(cell_of(doc(&s), title, &addr).0.as_deref(), Some(formula.as_str()), "{addr:?}");
    }
}

// ---- #12: a title field that reads its own cells is not moved onto the container -------------------------------------------------------------------------------

#[test]
fn a_designed_container_whose_title_reads_its_own_cells_is_refused_an_older_style() {
    // s1-00 #12: `container.style` refuses to move a heading that reads its holder's own cells, in both directions.
    let mut s = blank_session();
    let (c, title) = designed(&mut s);
    run(&mut s, "text.insert_field", json!({"id": title, "category": "geometry", "field": "width"}));
    let before = snapshot(&s);
    let e = s.execute("container.style", &json!({"ids": [c], "style": "tint"})).unwrap_err().to_string();
    assert!(
        e.contains(&format!("container {c}'s heading holds a field that reads the title's own cells, which an older style would move to the container: change the field, or choose a design")),
        "{e}"
    );
    assert_eq!(snapshot(&s), before, "a refusal changes nothing");
    // Another design keeps the title and its field.
    run(&mut s, "container.style", json!({"ids": [c], "style": "reed-sleeve"}));
}

// ---- #16: a text margin cell is no margin ----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_lanes_text_margin_cell_is_no_margin_and_the_default_stands() {
    // s1-00 #16: the reference's cell is read only where it holds a number, and a lane has no other margin.
    let (mut s, r) = made("horizontal");
    let lane = ids(&r["lanes"])[0];
    put(&mut s, lane, &user_addr("msvSDContainerMargin"), text_row("none"));
    put(&mut s, lane, &user_addr("DiaCraftContainerMargin"), constant("0.375").with_unit("IN"));
    let info = run(&mut s, "container.info", json!({"ids": [lane]}));
    assert!(near(info["containers"][0]["margin"].as_f64().unwrap(), 0.25), "{info}");
}

// ---- #17: a style row that is a formula with no saved value ---------------------------------------------------------------------------------------------------

#[test]
fn words_typed_on_a_bar_are_white_when_the_style_row_is_an_unsaved_formula() {
    // s1-00 #17. DiaCraft writes the row as a constant text; a hand-made file may hold a formula and no value.
    let (s, r) = made("horizontal");
    let frame = frame_of(&r);
    let mut model = doc(&s).clone();
    let at = SheetRef::Shape(model.find_shape(Owner::Page(1), frame).unwrap());
    model.counted_mut(&at).unwrap().set_cell(&user_addr("DiaCraftContainerStyle"), Cell::with_formula("\"cff-frame\"", None)).unwrap();
    let mut s = Session::with_test_document(model).unwrap();
    assert_eq!(value_of(doc(&s), frame, &user_addr("DiaCraftContainerStyle")), None, "the fixture's row has no saved value");
    run(&mut s, "shape.set_text", json!({"id": frame, "text": "Title", "page": 1}));
    assert_eq!(colour_of(doc(&s), frame, &char_colour()).as_deref(), Some("#ffffff"));
}

// ---- #11: DoNotContain wherever it comes ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_whose_do_not_contain_comes_after_32_categories_is_refused() {
    // s1-00 #11.
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 8.0);
    let words: Vec<String> = (1..=32).map(|n| format!("c{n}")).chain(std::iter::once("DoNotContain".to_owned())).collect();
    put(&mut s, shape, &user_addr("msvShapeCategories"), text_row(&words.join(";")));
    let c = add_container(&mut s, json!({"x": 5.0, "y": 3.0, "width": 2.0, "height": 2.0}));
    let before = snapshot(&s);
    let e = s.execute("container.add_member", &json!({"ids": [shape], "container": c})).unwrap_err().to_string();
    assert!(e.contains(&format!("shape {shape} joins no container: its User.msvShapeCategories says DoNotContain")), "{e}");
    assert_eq!(snapshot(&s), before);
}

// ---- #13: a title block frame is not snapped off the middle of its page --------------------------------------------------------------------------------------

#[test]
fn a_page_sized_frame_dropped_by_a_guide_stays_on_the_middle_of_the_page() {
    // s1-00 #13. The guide stands 0.04 in past the right edge the master's box would have had round the drop point.
    let mut s = blank_session();
    const MASTER_WIDTH: f64 = 8.267_716_535_433_072;
    run(&mut s, "snap.set", json!({"ruler": false, "grid": false, "guides": true}));
    let x = 3.0;
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": x + MASTER_WIDTH / 2.0 + 0.04}));
    let out = run(&mut s, "shape.drop", json!({"master": "title-blocks.frame", "page": 1, "x": x, "y": 5.0, "snap": true}));
    let id = id_of(&out);
    let d = doc(&s);
    let (pin, width) = (num(d, id, "PinX"), num(d, id, "Width"));
    assert!(near(pin, width / 2.0), "the frame stands on the middle of the page: PinX {pin}, Width {width}: {out}");
    assert_eq!((out["snap"]["dx"].as_f64(), out["snap"]["dy"].as_f64()), (Some(0.0), Some(0.0)), "{out}");
    check_session(&s).unwrap();
}
