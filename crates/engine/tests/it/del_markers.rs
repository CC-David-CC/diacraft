//! A deleted-member marker is not a shape, in the engine: it raises no warning, takes no `ID` from a
//! new shape, is not drawn, selected, listed or exported, is never written into by an edit, and is kept for the save in VSDX and `.diacraft`.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::stencil_open::Dir;
use crate::{check_session, run};

const MARKER_ID: u32 = u32::MAX;

fn member(id: u32, text: &str) -> String {
    format!(
        r#"<Shape ID="{id}" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Section N="Property"><Row N="Tag"><Cell N="Value" V="{text}" U="STR"/></Row></Section><Text>{text}</Text></Shape>"#
    )
}

const MEMBER_11: &str = r#"<Shape ID="11" MasterShape="6"><Cell N="PinX" V="0.5"/></Shape>"#;
const MARKER_7: &str = r#"<Shape ID="4294967295" MasterShape="7" Del="1"/>"#;
const MARKER_8: &str = r#"<Shape ID="4294967295" MasterShape="8" Del="1"/>"#;

/// Master 2 (group 5 of members 6, 7 and 8, each with a text of its own; each shape holds its local pin at its middle, as a file of a drawing program writes it) and on page 1 instance 10 of it with `members`.
fn drawing_bytes(members: &str) -> Vec<u8> {
    let master = format!(
        r#"<Shape ID="5" Type="Group"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="2"/><Cell N="Height" V="2"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="1" F="Height*0.5"/><Shapes>{}{}{}</Shapes></Shape>"#,
        member(6, "Six"),
        member(7, "Seven"),
        member(8, "Eight")
    );
    let page = format!(r#"<Shape ID="10" Type="Group" Master="2"><Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Shapes>{members}</Shapes></Shape>"#);
    let sized = PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&page);
    VsdxBuilder::new().master(MasterSpec::new(2, "M").shapes(&master)).page(sized).build()
}

/// V31 opened from a file, with what the open answered: member 11 for member 6, and a marker each for 7 and 8.
fn v31(dir: &Dir) -> (Session, Value) {
    let path = dir.write("v31.vsdx", &drawing_bytes(&format!("{MEMBER_11}{MARKER_7}{MARKER_8}")));
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path": path}));
    (s, opened)
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

/// Every marker of the drawing's pages, in document order.
fn markers(s: &Session) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<Shape>> = doc(s).pages.iter().flat_map(|p| p.shapes.iter().rev().cloned()).collect();
    while let Some(shape) = stack.pop() {
        if shape.del {
            out.push(Arc::clone(&shape));
        }
        stack.extend(shape.children.iter().rev().cloned());
    }
    out
}

/// What a marker is: its `ID`, the member it deletes, and nothing else.
fn is_a_marker_of(marker: &Shape, master_shape: u32) {
    assert!(marker.del && marker.id == MARKER_ID && marker.master_shape == Some(master_shape), "{marker:?}");
    assert!(marker.sheet.cells.is_empty() && marker.sheet.sections.is_empty() && marker.text.is_none() && marker.children.is_empty(), "{marker:?}");
}

fn assert_markers(s: &Session, how: &str) {
    let found = markers(s);
    assert_eq!(found.len(), 2, "{how}");
    is_a_marker_of(&found[0], 7);
    is_a_marker_of(&found[1], 8);
}

fn svg(s: &mut Session, dir: &Dir, name: &str) -> String {
    let path = dir.path(name);
    run(s, "file.export", json!({"path": path, "page": 1}));
    std::fs::read_to_string(path).unwrap()
}

/// The members the drawing still has are drawn, and nothing of the deleted ones.
fn assert_draws_member_six_only(s: &mut Session, dir: &Dir, name: &str) {
    let drawn = svg(s, dir, name);
    assert!(drawn.contains("Six"), "{name}: member 11 is drawn: {drawn}");
    assert!(!drawn.contains("Seven") && !drawn.contains("Eight"), "{name}: nothing of members 7 and 8 is drawn: {drawn}");
}

fn drop_rectangle(s: &mut Session, x: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn v31_opens_with_no_warning_and_the_markers_kept_for_the_save() {
    let dir = Dir::new();
    let (s, opened) = v31(&dir);
    assert!(!opened.to_string().contains("two shapes"), "{opened}");
    assert_markers(&s, "as opened");
    check_session(&s).unwrap();
}

/// A shape dropped on a page that holds markers: 0.2.6 refused it with "no shape ids are left on the page", as the new `ID` was the highest on the page plus one and the markers hold
/// the highest there is.
#[test]
fn v31_a_new_shape_takes_the_next_id_and_no_marker_keeps_one_from_it() {
    let dir = Dir::new();
    let (mut s, _) = v31(&dir);
    assert_eq!(markers(&s).iter().map(|m| m.id).collect::<Vec<_>>(), [MARKER_ID, MARKER_ID], "the page holds markers of the highest ID there is");
    let first = drop_rectangle(&mut s, 7.0);
    assert!(first < MARKER_ID, "{first}");
    assert_eq!(first, 12, "the highest of the shapes is 11: the markers' ID is none of theirs");
    assert_eq!(drop_rectangle(&mut s, 5.0), 13);
    assert_markers(&s, "after two drops");
    check_session(&s).unwrap();
}

#[test]
fn v31_grouping_and_copying_work_on_a_page_with_markers() {
    let dir = Dir::new();
    let (mut s, _) = v31(&dir);
    let new = drop_rectangle(&mut s, 7.0);
    let grouped = run(&mut s, "shape.group", json!({"ids": [10, new], "page": 1}));
    assert_eq!(grouped["id"], json!(13), "{grouped}");
    run(&mut s, "edit.undo", json!({}));
    let pasted = run(&mut s, "shape.duplicate", json!({"ids": [10], "page": 1}));
    assert_eq!(pasted["ids"].as_array().unwrap().len(), 1, "the instance is one shape: {pasted}");
    // The copy deletes the same two members.
    let found = markers(&s);
    assert_eq!(found.len(), 4);
    is_a_marker_of(&found[2], 7);
    is_a_marker_of(&found[3], 8);
    check_session(&s).unwrap();
}

#[test]
fn v31_nothing_of_a_deleted_member_is_drawn_found_or_exported() {
    let dir = Dir::new();
    let (mut s, _) = v31(&dir);
    assert_draws_member_six_only(&mut s, &dir, "v31.svg");
    for (what, name) in [("Seven", "seven"), ("Eight", "eight")] {
        let found = run(&mut s, "edit.find", json!({"what": what}));
        assert!(found["matches"].as_array().unwrap().is_empty(), "{name}: {found}");
    }
    let drawio = dir.path("v31.drawio");
    run(&mut s, "file.save_as", json!({"path": drawio}));
    let written = std::fs::read_to_string(drawio).unwrap();
    assert!(written.contains("Six"), "{written}");
    assert!(!written.contains("Seven") && !written.contains("Eight") && !written.contains("4294967295"), "{written}");
}

/// Every command that writes through a group (or the instance) leaves the markers as they were.
#[test]
fn v31_no_edit_writes_into_a_marker() {
    let dir = Dir::new();
    let (mut s, _) = v31(&dir);
    let before = markers(&s);
    let edits: Vec<(&str, Value)> = vec![
        ("shape.move", json!({"ids": [10], "dx": 0.5, "dy": 0.25})),
        ("shape.resize", json!({"id": 10, "x": 3, "y": 3, "width": 3, "height": 3})),
        ("shape.rotate", json!({"ids": [10], "by": 90})),
        ("shape.flip", json!({"ids": [10], "axis": "horizontal"})),
        ("shape.format", json!({"ids": [10], "fill": "#ff0000", "line": "#00ff00"})),
        ("text.format", json!({"ids": [10], "bold": true, "size": 14})),
        ("shape.protect", json!({"ids": [10], "locks": {"width": true, "text_edit": true}})),
        ("shape.protect", json!({"ids": [10], "locks": {"width": false, "text_edit": false}})),
        ("layer.add", json!({"name": "Marked", "page": 1})),
        ("layer.assign", json!({"ids": [10], "layers": ["Marked"], "page": 1})),
        ("theme.apply", json!({"theme": "tidepool"})),
        ("theme.apply", json!({"theme": "none"})),
        ("shape.set_text", json!({"id": 11, "text": "Six edited"})),
        ("sheet.set_cell", json!({"id": 11, "page": 1, "cell": "FillForegnd", "formula": "RGB(1,2,3)"})),
        ("text.update_fields", json!({})),
        ("shape.order", json!({"ids": [11], "to": "front"})),
    ];
    // Every command is run and every failure is said at once: a command refused for its parameters would hide the ones after it.
    let mut failed = Vec::new();
    for (command, params) in edits {
        if let Err(e) = s.execute(command, &params) {
            failed.push(format!("{command} {params}: {e}"));
            continue;
        }
        if markers(&s) != before {
            failed.push(format!("{command} {params}: the markers changed: {:?}", markers(&s)));
        }
        check_session(&s).unwrap();
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    assert_markers(&s, "after every edit");
}

/// The markers survive every save, and the drawing read back shows member 11 and nothing of the deleted ones, with no warning.
fn round_trip(name: &str, then: &str) {
    let dir = Dir::new();
    let (mut s, _) = v31(&dir);
    let path = dir.path(name);
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    let opened = run(&mut back, "file.open", json!({"path": path}));
    assert!(!opened.to_string().contains("two shapes"), "{name}: {opened}");
    assert_markers(&back, name);
    assert_draws_member_six_only(&mut back, &dir, "trip.svg");
    assert_eq!(drop_rectangle(&mut back, 7.0), 12, "{name}: no marker keeps an ID");
    check_session(&back).unwrap();
    // And the drawing so read saves on to a VSDX file that holds them.
    let on = dir.path(then);
    run(&mut back, "file.save_as", json!({"path": on}));
    let mut last = Session::isolated();
    run(&mut last, "file.open", json!({"path": on}));
    assert_markers(&last, then);
    assert_draws_member_six_only(&mut last, &dir, "last.svg");
}

#[test]
fn a_vsdx_save_keeps_the_markers() {
    round_trip("trip.vsdx", "on.vsdx");
}

#[test]
fn a_diacraft_save_keeps_the_markers() {
    round_trip("trip.diacraft", "on.vsdx");
}

#[test]
fn a_save_of_an_edit_of_member_11_keeps_the_markers() {
    let dir = Dir::new();
    let (mut s, _) = v31(&dir);
    run(&mut s, "shape.set_text", json!({"id": 11, "text": "Six edited"}));
    run(&mut s, "file.save_as", json!({"path": dir.path("edited.vsdx")}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("edited.vsdx")}));
    assert_markers(&back, "edited");
    assert!(svg(&mut back, &dir, "edited.svg").contains("Six edited"));
}

// ------------------------------------------------------------------------------------------------------------------------------ .odg

/// The element index, the high-water mark and the warnings a read of the `.odg` at `path` gives, with the parts `content.xml` and DiaCraft's document file as text.
struct Odg {
    elements: u32,
    high_water: u32,
    /// How many warnings of a marker that does not read, and of an `ID` held twice.
    warned: (u64, u64),
    content: String,
    docfile: String,
}

fn odg(path: &str) -> Odg {
    let bytes = std::fs::read(path).unwrap();
    let limits = diacraft_odg::Limits::default();
    let (_, report) = diacraft_odg::read(&bytes, &limits).unwrap();
    let package = diacraft_odg::package::Package::read(&bytes, &limits).unwrap();
    let text = |name: &str| package.part(name).map(|b| String::from_utf8(b.to_vec()).unwrap()).unwrap_or_default();
    let page = report.index.page(0).unwrap();
    Odg {
        elements: page.elements(),
        high_water: page.high_water(),
        warned: (report.warned("diacraft_marker_unread"), report.warned("diacraft_id_repeated")),
        content: text("content.xml"),
        docfile: text("DiaCraft/document.xml"),
    }
}

/// How many of the markers the document file holds say `at`.
fn marker_elements(docfile: &str, at: u32) -> usize {
    docfile.matches(&format!("<diacraft:marker at=\"{at}\">")).count()
}

/// Opens the file at `path` in a new session, with what the open answered.
fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// Saves `s` as `name` and gives the answer of the save and the path.
fn save_as(s: &mut Session, dir: &Dir, name: &str) -> (Value, String) {
    let path = dir.path(name);
    let saved = run(s, "file.save_as", json!({"path": path}));
    (saved, path)
}

/// The members `ids` of the group `group` of page 1, as markers or not.
fn member_kinds(s: &Session, group: u32) -> Vec<(u32, Option<u32>, bool)> {
    let shape = doc(s).pages.get(0).unwrap().shapes.iter().find(|s| s.id == group).unwrap();
    shape.children.iter().map(|c| (c.id, c.master_shape, c.del)).collect()
}

const KEPT: &str = "Kept6";

/// What the check after the save found of the drawing as the save read it back: nothing. The instance's frame is the master's size, which is no longer the box of its members once members are
/// deleted, and the group's entry keeps it as it keeps any such frame, so no shape differs in position, size or outline, and no shape, text or formula is missing.
fn assert_the_check_finds_nothing(saved: &Value) {
    assert_eq!(saved["checked"]["done"], json!(true), "{saved}");
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
}

/// The book drawing's case, synthetic: master 2 is a group of 121 members (6 to 126); instance 10 keeps member 127 for member 6 and deletes the 120 others; 50 rectangles of the
/// page's own stand beside it.
fn book_bytes() -> Vec<u8> {
    let members: String = (6..=126u32).map(|id| member(id, &if id == 6 { KEPT.to_owned() } else { format!("Deleted{id}") })).collect();
    let master = format!(
        r#"<Shape ID="5" Type="Group"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="2"/><Cell N="Height" V="2"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="1" F="Height*0.5"/><Shapes>{members}</Shapes></Shape>"#
    );
    let markers: String = (7..=126u32).map(|ms| format!(r#"<Shape ID="4294967295" MasterShape="{ms}" Del="1"/>"#)).collect();
    let instance = format!(
        r#"<Shape ID="10" Type="Group" Master="2"><Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Shapes><Shape ID="127" MasterShape="6"><Cell N="PinX" V="0.5"/></Shape>{markers}</Shapes></Shape>"#
    );
    let rectangles: String = (200..250u32)
        .map(|id| {
            format!(
                r#"<Shape ID="{id}" Type="Shape" NameU="Rect.{id}" Name="Rect.{id}"><Cell N="PinX" V="{}"/><Cell N="PinY" V="8"/><Cell N="Width" V="0.1"/><Cell N="Height" V="0.1"/><Cell N="LocPinX" V="0.05" F="Width*0.5"/><Cell N="LocPinY" V="0.05" F="Height*0.5"/></Shape>"#,
                0.1 + f64::from(id - 200) * 0.15
            )
        })
        .collect();
    let sized =
        PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&format!("{instance}{rectangles}"));
    VsdxBuilder::new().master(MasterSpec::new(2, "M").shapes(&master)).page(sized).build()
}

/// The 120 markers, in the order of the members they delete.
fn assert_book_markers(s: &Session, how: &str) {
    let found = markers(s);
    assert_eq!(found.len(), 120, "{how}");
    for (marker, ms) in found.iter().zip(7..=126u32) {
        is_a_marker_of(marker, ms);
    }
}

fn shapes_on_page_one(s: &Session) -> usize {
    let mut stack: Vec<&Arc<Shape>> = doc(s).pages.get(0).unwrap().shapes.iter().collect();
    let mut n = 0;
    while let Some(shape) = stack.pop() {
        if !shape.del {
            n += 1;
            stack.extend(shape.children.iter());
        }
    }
    n
}

#[test]
fn v156_the_book_drawing_with_120_markers_saves_as_odg_and_keeps_them() {
    let dir = Dir::new();
    let path = dir.write("book.vsdx", &book_bytes());
    let mut s = opened(&path);
    assert_eq!(shapes_on_page_one(&s), 52);
    assert_book_markers(&s, "as opened");
    let (_, odg_path) = save_as(&mut s, &dir, "book.odg");
    let file = odg(&odg_path);
    assert_eq!((file.elements, file.high_water), (52, 249), "the group, its member and the 50 rectangles; no marker in the index");
    assert!(!file.content.contains("4294967295"), "no element stands for a marker");
    assert_eq!(marker_elements(&file.docfile, 1), 120, "each marker rides after member 127");
    assert_eq!(file.warned, (0, 0), "no warning of a marker or a repeated ID");
    let mut back = opened(&odg_path);
    assert_eq!(shapes_on_page_one(&back), 52, "no marker is counted");
    assert_book_markers(&back, "from .odg");
    let drawn = svg(&mut back, &dir, "book.svg");
    assert!(drawn.contains(KEPT) && !drawn.contains("Deleted"), "{drawn}");
    assert_eq!(drop_rectangle(&mut back, 7.0), 250, "the highest of the page's shapes is 249");
    check_session(&back).unwrap();
    let (_, on) = save_as(&mut back, &dir, "on.vsdx");
    assert_book_markers(&opened(&on), "from the VSDX save of the .odg");
}

#[test]
fn v155_two_markers_ride_in_the_instance_entry_and_come_back() {
    let dir = Dir::new();
    let (mut s, _) = v31(&dir);
    let (saved, odg_path) = save_as(&mut s, &dir, "two.odg");
    let file = odg(&odg_path);
    assert_eq!(file.elements, 2, "the group and member 11");
    assert!(!file.content.contains("4294967295"), "{}", file.content);
    assert_eq!(marker_elements(&file.docfile, 1), 2, "{}", file.docfile);
    let bytes = std::fs::read(&odg_path).unwrap();
    let mut back = opened(&odg_path);
    assert_markers(&back, "from .odg");
    assert_eq!(member_kinds(&back, 10), [(11, Some(6), false), (MARKER_ID, Some(7), true), (MARKER_ID, Some(8), true)]);
    assert_draws_member_six_only(&mut back, &dir, "two.svg");
    // A save into the file with no edit leaves its bytes as they were.
    run(&mut back, "file.save", json!({}));
    assert_eq!(std::fs::read(&odg_path).unwrap(), bytes, "a save with no edit is no edit");
    assert_eq!(drop_rectangle(&mut back, 7.0), 12, "no marker keeps an ID");
    check_session(&back).unwrap();
    // The VSDX save of the drawing read back writes the markers as the file has them.
    let (_, on) = save_as(&mut opened(&odg_path), &dir, "on.vsdx");
    let last = opened(&on);
    assert_markers(&last, "VSDX from the .odg");
    assert_eq!(member_kinds(&last, 10), [(11, Some(6), false), (MARKER_ID, Some(7), true), (MARKER_ID, Some(8), true)]);
    assert_the_check_finds_nothing(&saved);
}

/// A save into the `.odg` that the markers are in, with an edit of member 11, keeps them.
#[test]
fn v155_an_edit_saved_into_the_odg_keeps_the_markers() {
    let dir = Dir::new();
    let (mut s, _) = v31(&dir);
    let (_, odg_path) = save_as(&mut s, &dir, "two.odg");
    let mut back = opened(&odg_path);
    run(&mut back, "shape.set_text", json!({"id": 11, "text": "Six edited"}));
    run(&mut back, "file.save", json!({}));
    let again = opened(&odg_path);
    assert_markers(&again, "after an edit of member 11 saved into the file");
    check_session(&again).unwrap();
    assert_eq!(marker_elements(&odg(&odg_path).docfile, 1), 2);
}

/// What a duplicate of instance 10 of the drawing that holds `members`, saved into the `.odg` it was first saved as, comes to: the markers the file holds after (or the refusal in words).
fn duplicate_into_the_odg(members: &str, name: &str) -> Result<usize, String> {
    let dir = Dir::new();
    let path = dir.write(&format!("{name}.vsdx"), &drawing_bytes(members));
    let mut s = opened(&path);
    let (_, odg_path) = save_as(&mut s, &dir, &format!("{name}.odg"));
    let mut back = opened(&odg_path);
    run(&mut back, "shape.duplicate", json!({"ids": [10], "page": 1}));
    back.execute("file.save", &json!({})).map_err(|e| e.to_string())?;
    let again = opened(&odg_path);
    check_session(&again)?;
    Ok(markers(&again).len())
}

/// A copy of the instance deletes the same two members: saved into the `.odg`, it holds its markers as the first does. (What the save does with the copy of an instance that has no marker is
/// the control: whatever it says of the copy's frame is no word about markers.)
#[test]
fn v155_a_duplicate_of_a_marked_instance_keeps_its_markers() {
    let with = duplicate_into_the_odg(&format!("{MEMBER_11}{MARKER_7}{MARKER_8}"), "with");
    let without = duplicate_into_the_odg(MEMBER_11, "without");
    assert_eq!(with.is_ok(), without.is_ok(), "markers change whether the copy saves: {with:?} against {without:?}");
    if let Ok(found) = with {
        assert_eq!(found, 4, "the instance and its copy hold two each");
    }
}

#[test]
fn v157_one_marker_stays_deleted_after_an_odg_save() {
    let dir = Dir::new();
    let eight = r#"<Shape ID="12" MasterShape="8"><Cell N="PinX" V="0.5"/></Shape>"#;
    let path = dir.write("one.vsdx", &drawing_bytes(&format!("{MEMBER_11}{MARKER_7}{eight}")));
    let mut s = opened(&path);
    let (saved, odg_path) = save_as(&mut s, &dir, "one.odg");
    let file = odg(&odg_path);
    assert_eq!(file.elements, 3, "the group and members 11 and 12");
    assert!(!file.content.contains("4294967295"), "{}", file.content);
    assert_eq!(marker_elements(&file.docfile, 1), 1, "{}", file.docfile);
    let mut back = opened(&odg_path);
    assert_eq!(member_kinds(&back, 10), [(11, Some(6), false), (MARKER_ID, Some(7), true), (12, Some(8), false)]);
    let drawn = svg(&mut back, &dir, "one.svg");
    assert!(drawn.contains("Six") && drawn.contains("Eight") && !drawn.contains("Seven"), "{drawn}");
    assert_eq!(drop_rectangle(&mut back, 7.0), 13);
    check_session(&back).unwrap();
    assert_the_check_finds_nothing(&saved);
}

#[test]
fn v159_an_instance_whose_members_are_all_deleted_keeps_its_markers() {
    let dir = Dir::new();
    let six = r#"<Shape ID="4294967295" MasterShape="6" Del="1"/>"#;
    let path = dir.write("none.vsdx", &drawing_bytes(&format!("{six}{MARKER_7}{MARKER_8}")));
    let mut s = opened(&path);
    let (_, odg_path) = save_as(&mut s, &dir, "none.odg");
    let file = odg(&odg_path);
    assert_eq!(file.elements, 1, "the instance is one element: {}", file.content);
    assert!(!file.content.contains("<draw:g "), "{}", file.content);
    assert!(file.content.contains("diacraft:master=\"2\""), "{}", file.content);
    let mut back = opened(&odg_path);
    assert_eq!(member_kinds(&back, 10), [(MARKER_ID, Some(6), true), (MARKER_ID, Some(7), true), (MARKER_ID, Some(8), true)]);
    let drawn = svg(&mut back, &dir, "none.svg");
    assert!(!drawn.contains("Six") && !drawn.contains("Seven") && !drawn.contains("Eight"), "{drawn}");
    check_session(&back).unwrap();
    let (_, on) = save_as(&mut back, &dir, "on.vsdx");
    assert_eq!(markers(&opened(&on)).len(), 3);
}

// ------------------------------------------------------------------------------------------------------------------------------: the frame of an instance
// A drawing whose shapes hold no `LocPinX` or `LocPinY` is no drawing a program writes: the `.odg` writer reads such a pin at the frame's corner, which moved each member by half its size and lost
// the instance's frame. With the cells a file has (every fixture here holds them), the frame of an instance sized by its master is kept whatever members it deletes.

/// The frame cells of the group `group` of page 1 as the model resolves them (a master's merged in), in inches, in the order `PinX`, `PinY`, `Width`, `Height`.
fn frame_of(s: &Session, group: u32) -> [f64; 4] {
    let d = doc(s);
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), group).unwrap();
    ["PinX", "PinY", "Width", "Height"].map(|name| {
        res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(f64::MAX)
    })
}

/// The drawing `bytes` (a VSDX file whose page holds the instance 10) saved as `.odg`, opened again and saved as VSDX: the instance holds the frame its master gives it each time, the
/// save says nothing of the frame, and the check after it finds no shape that differs.
fn assert_the_instance_keeps_its_frame(bytes: &[u8], name: &str) {
    let dir = Dir::new();
    let path = dir.write(&format!("{name}.vsdx"), bytes);
    let mut s = opened(&path);
    let before = frame_of(&s, 10);
    let (saved, odg_path) = save_as(&mut s, &dir, &format!("{name}.odg"));
    let file = odg(&odg_path);
    let mut back = opened(&odg_path);
    let after = frame_of(&back, 10);
    let (_, on) = save_as(&mut back, &dir, &format!("{name}-on.vsdx"));
    let last = frame_of(&opened(&on), 10);
    let mut bad: Vec<String> = Vec::new();
    if saved["warnings"].to_string().contains("frame of group") {
        bad.push("the save says the frame of the group is not kept".to_owned());
    }
    if saved["checked"]["classes"] != json!([]) {
        bad.push(format!("the check after the save finds {}", saved["checked"]["classes"]));
    }
    for (what, now) in [("the .odg read again", after), ("the VSDX save of that", last)] {
        if before.iter().zip(&now).any(|(a, b)| (a - b).abs() > 1e-6) {
            bad.push(format!("{what}: the frame (pin x, pin y, width, height) is {now:?}, and the instance had {before:?}"));
        }
    }
    assert!(bad.is_empty(), "{name}: {}\nwarnings: {}\ndocument file: {}", bad.join("\n"), saved["warnings"], file.docfile);
}

#[test]
fn b_an_instance_sized_by_its_master_keeps_its_frame_when_two_members_are_deleted() {
    assert_the_instance_keeps_its_frame(&drawing_bytes(&format!("{MEMBER_11}{MARKER_7}{MARKER_8}")), "two");
}

#[test]
fn b_an_instance_sized_by_its_master_keeps_its_frame_when_one_member_is_deleted() {
    let eight = r#"<Shape ID="12" MasterShape="8"><Cell N="PinX" V="0.5"/></Shape>"#;
    assert_the_instance_keeps_its_frame(&drawing_bytes(&format!("{MEMBER_11}{MARKER_7}{eight}")), "one");
}

#[test]
fn b_the_book_instance_with_120_deleted_members_keeps_its_frame() {
    assert_the_instance_keeps_its_frame(&book_bytes(), "book");
}
