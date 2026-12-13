//! Copy in one drawing and paste in another: two sessions that share nothing but the bytes of the shapes format, as two programs share the
//! system clipboard. The source gives the bytes of what `edit.copy` took (`Session::clipboard_fragment`), the destination takes them as what the clipboard
//! holds (`Session::receive_clipboard`) and pastes them with `edit.paste`.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{
    CellAddr, ColorEntry, Document, FaceName, ForeignData, Owner, RawNode, Resolver, SectionKey, SectionName, ShapeType, SheetRef, TextPart,
};
use diacraft_engine::draw::{shape_corners, shown_parts_with};
use diacraft_engine::{ClipboardOffer, EngineError, Received, Session};
use diacraft_native::fragment;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use serde_json::{Value as Json, json};

use crate::across::png;
use crate::edit::{doc, drop_shape, id_of, num, paste_step};
use crate::edit_foreign::Dir;
use crate::{Snapshot, blank_session, run, snapshot};

const TOL: f64 = 1.0e-6;

/// The `ID`s an answer holds under `ids`.
fn ids_of(result: &Json) -> Vec<u32> {
    result["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

/// The text a shape of page 1 shows: its own, or its master's.
fn label(d: &Document, id: u32) -> String {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    shown_parts_with(&Resolver::new(d), &at)
        .iter()
        .filter_map(|p| match p {
            TextPart::Chars(text) | TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

fn corners(d: &Document, id: u32) -> [(f64, f64); 4] {
    shape_corners(d, 1, id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn same_corners(a: [(f64, f64); 4], b: [(f64, f64); 4]) -> bool {
    a.iter().zip(&b).all(|(x, y)| (x.0 - y.0).abs() < TOL && (x.1 - y.1).abs() < TOL)
}

/// What a cell directly under shape `id` of page 1 reads as, through inheritance.
fn text_of(d: &Document, id: u32, cell: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn formula_of(d: &Document, id: u32, cell: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id)?;
    d.shape(&at)?.sheet.cell(cell).and_then(|c| c.formula.text().map(str::to_owned))
}

fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|s| s.id).collect()
}

fn connects_from(d: &Document, from: u32) -> Vec<(String, u32)> {
    d.page(1)
        .unwrap()
        .connects
        .iter()
        .filter(|c| c.from_sheet == from)
        .map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet))
        .collect()
}

fn assert_unchanged(s: &Session, before: &Snapshot, what: &str) {
    let now = snapshot(s);
    assert_eq!(now.document, before.document, "{what}: the document");
    assert_eq!((now.undo_steps, now.redo_steps, now.revision), (before.undo_steps, before.redo_steps, before.revision), "{what}: no step");
}

/// The bytes the destination's clipboard is given: what `edit.copy` took, in the shapes format.
pub(super) fn fragment_of(s: &Session) -> Vec<u8> {
    let made = s.clipboard_fragment().expect("the copy can be written").expect("the clipboard holds shapes");
    assert_eq!(made.not_carried, None);
    made.fragment
}

/// Hands `bytes` to the session as what the system clipboard holds, then pastes → the answer of `edit.paste`.
pub(super) fn paste_from(s: &mut Session, bytes: &[u8]) -> Json {
    s.receive_clipboard(ClipboardOffer::Shapes(bytes)).expect("the shapes are read");
    run(s, "edit.paste", json!({}))
}

fn write_picture(dir: &Dir, name: &str, shade: u8) -> String {
    let path = dir.path(name);
    std::fs::write(&path, png(shade)).unwrap();
    path
}

/// The fixture of the clipboard spec: rectangle A (2 by 1, red, `Alpha`), rectangle B (2 by 1, blue, dashed 2 pt, `Ünïcødé ✓`), a connector from A to B glued
/// at both ends with an arrow at B, and a group of two circles of half an inch.
struct Fixture {
    s: Session,
    a: u32,
    b: u32,
    connector: u32,
    group: u32,
}

impl Fixture {
    fn build() -> Fixture {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "rectangle", 2.0, 6.0);
        let b = drop_shape(&mut s, "rectangle", 7.0, 6.0);
        for (id, x) in [(a, 1.0), (b, 6.0)] {
            run(&mut s, "shape.resize", json!({"id": id, "x": x, "y": 5.5, "width": 2.0, "height": 1.0}));
        }
        run(&mut s, "shape.set_text", json!({"id": a, "text": "Alpha"}));
        run(&mut s, "shape.set_text", json!({"id": b, "text": "Ünïcødé ✓"}));
        run(&mut s, "shape.format", json!({"ids": [a], "fill": "#FF0000"}));
        run(&mut s, "shape.format", json!({"ids": [b], "fill": "#0000FF", "pattern": 2, "weight": 2.0}));
        let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
        run(&mut s, "shape.format", json!({"ids": [connector], "end_arrow": 4}));
        let first = drop_shape(&mut s, "ellipse", 2.0, 3.0);
        let second = drop_shape(&mut s, "ellipse", 3.0, 3.0);
        for (id, x) in [(first, 1.75), (second, 2.75)] {
            run(&mut s, "shape.resize", json!({"id": id, "x": x, "y": 2.75, "width": 0.5, "height": 0.5}));
        }
        let group = id_of(&run(&mut s, "shape.group", json!({"ids": [first, second]})));
        Fixture { s, a, b, connector, group }
    }

    fn ids(&self) -> [u32; 4] {
        [self.a, self.b, self.connector, self.group]
    }
}

/// A destination drawing that already holds shapes, so that the `ID`s of the source are taken.
fn destination() -> Session {
    let mut s = blank_session();
    for k in 0..6 {
        let id = drop_shape(&mut s, "diamond", 1.0 + f64::from(k), 1.0);
        run(&mut s, "shape.set_text", json!({"id": id, "text": format!("Held {k}")}));
    }
    s
}

#[test]
fn two_sessions_exchange_the_fixture_with_new_ids_labels_glue_group_and_bounds_in_one_step() {
    let mut source = Fixture::build();
    let ids = source.ids();
    run(&mut source.s, "edit.copy", json!({"ids": ids}));
    let bytes = fragment_of(&source.s);
    let before_source = snapshot(&source.s);
    let mut dest = destination();
    let before = snapshot(&dest);
    let held: BTreeSet<u32> = top(doc(&dest)).into_iter().collect();

    assert_eq!(dest.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap(), Received::Replaced);
    assert_unchanged(&dest, &before, "taking the offer edits nothing");
    let answer = run(&mut dest, "edit.paste", json!({}));
    let ids = ids_of(&answer);
    assert_eq!(ids.len(), 4, "A, B, the connector and the group: {answer}");
    assert_eq!(answer["created"], 6, "the group's two circles are made too");
    let [a, b, connector, group] = [ids[0], ids[1], ids[2], ids[3]];
    let d = doc(&dest);
    // Fresh identities: above every ID the destination had, and no two alike.
    let all: BTreeSet<u32> = ids.iter().copied().collect();
    assert!(all.len() == 4 && all.iter().all(|id| !held.contains(id) && *id > 6), "{ids:?}");
    assert_eq!(top(d).len(), held.len() + 4);
    // Labels and looks.
    assert_eq!((label(d, a), label(d, b)), ("Alpha".to_owned(), "Ünïcødé ✓".to_owned()));
    for (made, from) in [(a, source.a), (b, source.b), (connector, source.connector), (group, source.group)] {
        let theirs = source.s.document().unwrap();
        assert!(same_corners(corners(d, made), corners(theirs, from)), "shape {from} lands where it was: bounds are kept");
        for cell in ["Width", "Height", "FillForegnd", "LinePattern", "LineWeight", "EndArrow"] {
            assert_eq!(text_of(d, made, cell), text_of(theirs, from, cell), "{cell} of {from}");
        }
    }
    // Editable shapes, and the glue between the copies.
    let mut glued = connects_from(d, connector);
    glued.sort();
    assert_eq!(glued, [("BeginX".to_owned(), a), ("EndX".to_owned(), b)]);
    let begin = formula_of(d, connector, "BegTrigger").or_else(|| formula_of(d, connector, "BeginX")).unwrap_or_default();
    assert!(begin.contains(&format!("Sheet.{a}!")) || begin.contains("_WALKGLUE"), "the formulas name the copy: {begin}");
    for id in [source.a, source.b] {
        assert!(!begin.contains(&format!("Sheet.{id}!")) || id == a || id == b, "no formula names a shape of the other drawing: {begin}");
    }
    let moved_from = (num(d, connector, "BeginX"), num(d, connector, "BeginY"));
    let members = d.shape(&d.find_shape(Owner::Page(1), group).unwrap()).unwrap().children.len();
    assert_eq!(members, 2, "the group is still a group");
    run(&mut dest, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": 1.0}));
    let begin = (num(doc(&dest), connector, "BeginX"), num(doc(&dest), connector, "BeginY"));
    assert!(
        (begin.0 - moved_from.0).abs() < TOL && (begin.1 - moved_from.1 - 1.0).abs() < TOL,
        "the connector's begin follows the copy: {begin:?} from {moved_from:?}"
    );
    run(&mut dest, "shape.set_text", json!({"id": a, "text": "Edited"}));
    assert_eq!(label(doc(&dest), a), "Edited");
    // The paste is one undo step, which gives the destination back exactly; the move and the edit are two more.
    for _ in 0..3 {
        run(&mut dest, "edit.undo", json!({}));
    }
    assert_eq!(snapshot(&dest).document, before.document, "one undo step for the paste");
    assert_unchanged(&source.s, &before_source, "the source");
}

/// The fragment holds the selected shapes and what they use: not one byte of the rest of the drawing.
#[test]
fn only_the_selection_and_what_it_needs_crosses() {
    let dir = Dir::new();
    let mut source = Fixture::build();
    let wanted = write_picture(&dir, "wanted.png", 40);
    let unwanted = write_picture(&dir, "unwanted.png", 200);
    let shown = id_of(&run(&mut source.s, "insert.picture", json!({"path": wanted, "x": 8.0, "y": 2.0})));
    let again = id_of(&run(&mut source.s, "insert.picture", json!({"path": wanted, "x": 9.0, "y": 2.0})));
    let private = drop_shape(&mut source.s, "triangle", 5.0, 2.0);
    run(&mut source.s, "shape.set_text", json!({"id": private, "text": "UNSELECTED-LABEL"}));
    run(&mut source.s, "insert.picture", json!({"path": unwanted, "x": 5.0, "y": 8.0}));
    run(&mut source.s, "layer.add", json!({"name": "Secret layer"}));
    run(&mut source.s, "layer.add", json!({"name": "Wiring"}));
    run(&mut source.s, "layer.assign", json!({"ids": [source.a], "layers": ["Wiring"]}));
    let mut ids = source.ids().to_vec();
    ids.extend([shown, again]);
    run(&mut source.s, "edit.copy", json!({"ids": ids}));
    let bytes = fragment_of(&source.s);

    let held = fragment::decode(&bytes, &fragment::limits()).unwrap();
    let page = held.document.pages.iter().next().unwrap();
    assert_eq!(held.document.pages.len(), 1);
    assert_eq!(page.shapes.len(), 6);
    let everything = format!("{:?}", held.document);
    assert!(!everything.contains("UNSELECTED-LABEL"), "an unselected shape's text");
    assert!(!everything.contains("Secret layer"), "a layer no selected shape is on");
    assert!(everything.contains("Wiring"));
    assert!(everything.contains("Alpha"));
    let pictures: Vec<Arc<[u8]>> = page.shapes.iter().filter_map(|s| s.foreign.as_ref()?.picture.as_ref().map(|m| Arc::clone(&m.bytes))).collect();
    assert_eq!(pictures.len(), 2);
    assert!(Arc::ptr_eq(&pictures[0], &pictures[1]), "the picture two shapes show is held once");
    assert_eq!(pictures[0].as_ref(), png(40).as_slice());
    let unwanted = png(200);
    assert!(!everything.contains(&format!("{unwanted:?}")), "an unselected picture");
    let kinds: BTreeSet<String> = held.document.masters.iter().filter_map(|m| m.name_u.as_deref().map(str::to_owned)).collect();
    assert!(!kinds.iter().any(|n| n.eq_ignore_ascii_case("triangle")), "a master no selected shape uses: {kinds:?}");
}

/// A shape on a layer lands on the destination's layer of that name, made if it is not there.
#[test]
fn a_pasted_shape_joins_the_layer_of_the_same_name_and_no_other() {
    let mut source = Fixture::build();
    run(&mut source.s, "layer.add", json!({"name": "Wiring", "color": "#00ff00"}));
    run(&mut source.s, "layer.assign", json!({"ids": [source.a], "layers": ["Wiring"]}));
    run(&mut source.s, "edit.copy", json!({"ids": [source.a, source.b]}));
    let bytes = fragment_of(&source.s);
    let mut dest = destination();
    run(&mut dest, "layer.add", json!({"name": "Notes"}));
    let made = ids_of(&paste_from(&mut dest, &bytes));
    let listed = run(&mut dest, "layer.list", json!({}));
    let layers = listed["layers"].as_array().unwrap();
    assert_eq!(layers.len(), 2, "{listed}");
    let wiring = layers.iter().find(|l| l["name"] == "Wiring").unwrap();
    assert_eq!(wiring["color"], "#00ff00", "the layer comes with its settings");
    assert_eq!(text_of(doc(&dest), made[0], "LayerMember").unwrap(), wiring["id"].to_string());
    assert_ne!(text_of(doc(&dest), made[1], "LayerMember").as_deref(), Some("0"), "B was on no layer and joins none");
    // The same paste again adds no second layer.
    run(&mut dest, "edit.paste", json!({}));
    assert_eq!(run(&mut dest, "layer.list", json!({}))["layers"].as_array().unwrap().len(), 2);
}

/// What a drawing keeps among the layer rows that it does not read stays after the row it followed, whichever rows the copy leaves out.
#[test]
fn a_kept_node_among_the_layer_rows_stays_beside_its_row_in_the_copy() {
    let mut source = Fixture::build();
    run(&mut source.s, "layer.add", json!({"name": "Left"}));
    run(&mut source.s, "layer.add", json!({"name": "Wiring"}));
    run(&mut source.s, "layer.assign", json!({"ids": [source.a], "layers": ["Wiring"]}));
    let mut d = doc(&source.s).clone();
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut page.sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name == SectionName::new("Layer")).unwrap();
    Arc::make_mut(section).passthrough.push(1, RawNode::Comment(Arc::from("after Left")));
    let mut s = session_on(d);
    run(&mut s, "edit.copy", json!({"ids": [source.a]}));
    let read = fragment::decode(&fragment_of(&s), &fragment::limits()).unwrap();
    let copied = read.document.pages.iter().next().unwrap().sheet.section(&SectionKey::new("Layer", None)).unwrap();
    assert_eq!(copied.rows.len(), 1);
    let places: Vec<u32> = copied.passthrough.iter().map(|p| p.after).collect();
    assert_eq!(places, [0], "the row it followed is left out: it stands ahead of the row kept");
}

/// A window that copies first and takes the shapes off only once the system clipboard has them: what a cut would take is known before it, and the cut that
/// keeps the clipboard is one undo step that leaves the published copy as it was.
#[test]
fn a_cut_that_keeps_the_clipboard_deletes_in_one_step_and_the_published_copy_stays() {
    let mut source = Fixture::build();
    run(&mut source.s, "edit.copy", json!({"ids": [source.a]}));
    let made = source.s.clipboard_fragment().unwrap().unwrap();
    source.s.clipboard_offered(&made.fragment).expect("a fragment");
    source.s.clipboard_published(&made.fragment).expect("a fragment");
    let takes = source.s.cut_takes(1, &[source.a]).unwrap();
    assert_eq!(takes.iter().map(|shape| shape.id).collect::<Vec<_>>(), [source.a]);
    let before = doc(&source.s).clone();
    run(&mut source.s, "edit.cut", json!({"ids": [source.a], "page": 1, "keep_clipboard": true}));
    assert!(doc(&source.s).find_shape(Owner::Page(1), source.a).is_none());
    assert!(source.s.holds_published_copy(), "the clipboard is as it was");
    run(&mut source.s, "edit.undo", json!({}));
    assert_eq!(doc(&source.s), &before);
    assert!(source.s.execute("edit.cut", &json!({"ids": [source.a], "keep_clipboard": 1})).is_err());
}

#[test]
fn what_a_cut_would_take_is_refused_as_the_cut_is_and_changes_nothing() {
    let mut source = Fixture::build();
    run(&mut source.s, "layer.add", json!({"name": "Fixed"}));
    run(&mut source.s, "layer.assign", json!({"ids": [source.a], "layers": ["Fixed"]}));
    run(&mut source.s, "layer.set", json!({"layer": "Fixed", "lock": true}));
    let before = snapshot(&source.s);
    let planned = source.s.cut_takes(1, &[source.a]).expect_err("a locked layer");
    assert_unchanged(&source.s, &before, "asking");
    let cut = source.s.execute("edit.cut", &json!({"ids": [source.a], "page": 1})).expect_err("a locked layer");
    assert_eq!(planned.to_string(), cut.to_string());
}

const MASTER_GUID: &str = "{11111111-2222-3333-4444-555555555555}";

/// A drawing with a style, a colour, a face and a master 7 that uses them, and an instance (shape 1) of it.
fn with_resources() -> Document {
    let mut d = DocBuilder::new()
        .style(40, StyleBuilder::new().name("Mine").cell("LineWeight", "0.05"))
        .master(
            7,
            MasterBuilder::new().name("Boxy").shape(
                ShapeBuilder::new(5)
                    .cell("Width", "1")
                    .cell("Height", "1")
                    .cell("LocPinX", "0.5")
                    .cell("LocPinY", "0.5")
                    .cell("FillForegnd", "24")
                    .links(Some(40), Some(40), Some(40)),
            ),
        )
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(1).master(7).cell("PinX", "3").cell("PinY", "3")))
        .build();
    d.colors = Arc::new(vec![ColorEntry { ix: 24, rgb: Arc::from("#123456") }]);
    d.fonts = Arc::new(vec![FaceName { name_u: Arc::from("Fancy Face"), raw: Default::default(), ext: Default::default() }]);
    let mut master = (**d.masters.get(0).unwrap()).clone();
    master.unique_id = Some(Arc::from(MASTER_GUID));
    d.masters.set(0, Arc::new(master)).unwrap();
    let mut page = (**d.pages.get(0).unwrap()).clone();
    let mut shape = (**page.shapes.get(0).unwrap()).clone();
    let mut sheet = (*shape.sheet).clone();
    sheet
        .set_cell(
            &CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Font"),
            diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("Fancy Face")),
        )
        .unwrap();
    shape.sheet = Arc::new(sheet);
    page.shapes.set(0, Arc::new(shape)).unwrap();
    d.pages.set(0, Arc::new(page)).unwrap();
    d
}

/// A session on `document`.
fn session_on(document: Document) -> Session {
    let mut s = blank_session();
    s.edit("Open", |d| {
        *d = document;
        Ok(())
    })
    .unwrap();
    s
}

/// A destination whose master 7, style 40 and colour 24 are other things.
fn colliding() -> Document {
    let mut d = DocBuilder::new()
        .style(40, StyleBuilder::new().name("Theirs").cell("LineWeight", "0.2"))
        .master(7, MasterBuilder::new().name("Round").shape(ShapeBuilder::new(5).cell("Width", "3")))
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(1).master(7).cell("PinX", "5").cell("PinY", "5")))
        .build();
    d.colors = Arc::new(vec![ColorEntry { ix: 24, rgb: Arc::from("#abcdef") }]);
    d
}

#[test]
fn a_master_brings_its_styles_colours_and_faces_and_an_id_another_master_holds_is_not_used_for_it() {
    let mut source = session_on(with_resources());
    run(&mut source, "edit.copy", json!({"ids": [1]}));
    let bytes = fragment_of(&source);
    let mut dest = session_on(colliding());
    let made = ids_of(&paste_from(&mut dest, &bytes))[0];
    let d = doc(&dest);
    let shape = d.shape(&d.find_shape(Owner::Page(1), made).unwrap()).unwrap();
    let master = d.master(shape.master.unwrap()).unwrap();
    assert_ne!(master.id, 7, "the destination's master 7 is another master");
    assert_eq!(master.name_u.as_deref(), Some("Boxy"));
    assert_eq!(master.unique_id.as_deref(), Some(MASTER_GUID));
    assert_eq!(d.shape(&d.find_shape(Owner::Page(1), 1).unwrap()).unwrap().master, Some(7), "the destination's own shape keeps its own");
    assert_eq!(d.master(7).unwrap().name_u.as_deref(), Some("Round"));
    assert_eq!(text_of(d, made, "Width").as_deref(), Some("1"));
    // The colour is found in the destination by its colour, under a number of its own.
    let ix: i64 = text_of(d, made, "FillForegnd").unwrap().parse().unwrap();
    assert_eq!(d.color(ix).map(|c| (c.r, c.g, c.b)), Some((0x12, 0x34, 0x56)));
    assert_eq!(d.color(24).map(|c| (c.r, c.g, c.b)), Some((0xab, 0xcd, 0xef)));
    // The style is the source's definition, not the destination's style of the same number.
    let master_shape = master.shapes.iter().next().unwrap();
    let style = d.style(master_shape.sheet.links.line.unwrap()).unwrap();
    assert_eq!(style.name_u.as_deref(), Some("Mine"));
    assert_eq!(style.sheet.cell("LineWeight").and_then(|c| c.value.as_ref()).and_then(|v| v.number()), Some(0.05));
    assert!(d.fonts.iter().any(|f| &*f.name_u == "Fancy Face"));
    // A second paste uses what the first one brought: no second master, style, colour or face.
    let counts = (d.masters.len(), d.styles.len(), d.colors.len(), d.fonts.len());
    run(&mut dest, "edit.paste", json!({}));
    let d = doc(&dest);
    assert_eq!((d.masters.len(), d.styles.len(), d.colors.len(), d.fonts.len()), counts);
}

#[test]
fn a_master_the_destination_already_holds_is_the_one_the_copy_uses() {
    let mut source = session_on(with_resources());
    run(&mut source, "edit.copy", json!({"ids": [1]}));
    let bytes = fragment_of(&source);
    let mut dest = session_on(with_resources());
    let before = doc(&dest).masters.len();
    let made = ids_of(&paste_from(&mut dest, &bytes))[0];
    let d = doc(&dest);
    assert_eq!(d.masters.len(), before);
    assert_eq!(d.shape(&d.find_shape(Owner::Page(1), made).unwrap()).unwrap().master, Some(7));
    // Two drawings that each dropped the same built-in master share it as well.
    let mut one = blank_session();
    drop_shape(&mut one, "rectangle", 2.0, 2.0);
    run(&mut one, "edit.copy", json!({"ids": [1]}));
    let mut two = blank_session();
    drop_shape(&mut two, "rectangle", 5.0, 5.0);
    paste_from(&mut two, &fragment_of(&one));
    assert_eq!(doc(&two).masters.len(), 1, "the built-in rectangle is held once");
}

#[test]
fn a_picture_keeps_its_bytes_beside_a_picture_of_the_same_name_and_shares_one_of_the_same_bytes() {
    let dir = Dir::new();
    let mine = write_picture(&dir, "mine.png", 10);
    let theirs = write_picture(&dir, "theirs.png", 90);
    let mut source = blank_session();
    run(&mut source, "insert.picture", json!({"path": mine, "x": 2.0, "y": 2.0}));
    run(&mut source, "insert.picture", json!({"path": mine, "x": 4.0, "y": 2.0}));
    run(&mut source, "edit.copy", json!({"ids": [1, 2]}));
    let bytes = fragment_of(&source);
    let mut dest = blank_session();
    run(&mut dest, "insert.picture", json!({"path": theirs, "x": 6.0, "y": 6.0}));
    let made = ids_of(&paste_from(&mut dest, &bytes));
    let media =
        |d: &Document, id: u32| d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().foreign.as_ref().unwrap().picture.clone().unwrap();
    let d = doc(&dest);
    let (own, first, second) = (media(d, 1), media(d, made[0]), media(d, made[1]));
    assert!(Arc::ptr_eq(&first, &second), "the shared picture stays one");
    assert_eq!(first.bytes.as_ref(), png(10).as_slice());
    assert_eq!(own.bytes.as_ref(), png(90).as_slice());
    assert_ne!(first.part, own.part, "two pictures do not share one name");
    // Pasted into a drawing that holds the same picture, it is that one.
    let mut again = blank_session();
    run(&mut again, "insert.picture", json!({"path": mine, "x": 6.0, "y": 6.0}));
    let made = ids_of(&paste_from(&mut again, &bytes));
    let d = doc(&again);
    assert!(Arc::ptr_eq(&media(d, 1), &media(d, made[0])));
}

/// A connector copied without its shapes ends as plain points where it was, and no formula reaches a shape of the destination that happens to have the same number.
#[test]
fn glue_to_what_stays_behind_is_taken_off_and_no_formula_reaches_the_other_drawing() {
    let mut source = Fixture::build();
    let reader = drop_shape(&mut source.s, "square", 9.0, 2.0);
    let a = source.a;
    run(&mut source.s, "sheet.set_cell", json!({"id": reader, "cell": "Width", "formula": format!("=Sheet.{a}!Width/2")}));
    run(&mut source.s, "edit.copy", json!({"ids": [source.connector, reader]}));
    let bytes = fragment_of(&source.s);
    let theirs = source.s.document().unwrap();
    let ends = (num(theirs, source.connector, "BeginX"), num(theirs, source.connector, "BeginY"));
    let width = num(theirs, reader, "Width");
    let mut dest = destination();
    let made = ids_of(&paste_from(&mut dest, &bytes));
    let d = doc(&dest);
    assert!(connects_from(d, made[0]).is_empty(), "no row of glue");
    assert!((num(d, made[0], "BeginX") - ends.0).abs() < TOL && (num(d, made[0], "BeginY") - ends.1).abs() < TOL);
    for cell in ["BeginX", "BeginY", "EndX", "EndY", "BegTrigger", "EndTrigger"] {
        assert!(!formula_of(d, made[0], cell).unwrap_or_default().contains("Sheet."), "{cell} reaches no shape");
    }
    assert_eq!(formula_of(d, made[1], "Width"), None, "a formula that read a shape left behind holds its value");
    assert!((num(d, made[1], "Width") - width).abs() < TOL);
}

/// What the window does after a copy: hands the shapes to the system clipboard and hears that it took them.
fn publish(s: &mut Session) -> Vec<u8> {
    let made = fragment_of(s);
    s.clipboard_offered(&made).expect("a fragment");
    s.clipboard_published(&made).expect("a fragment");
    made
}

#[test]
fn the_same_offer_pasted_again_steps_on_and_adds_nothing_twice() {
    let mut source = Fixture::build();
    run(&mut source.s, "edit.copy", json!({"ids": [source.a]}));
    let first = fragment_of(&source.s);
    let mut dest = blank_session();
    drop_shape(&mut dest, "pentagon", 4.0, 4.0);
    run(&mut dest, "edit.copy", json!({"ids": [1]}));
    let own = publish(&mut dest);
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Shapes(&own)).unwrap(), Received::Local, "what it put there is its own copy");
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Shapes(&first)).unwrap(), Received::Replaced, "the newer offer wins");
    let one = ids_of(&run(&mut dest, "edit.paste", json!({})))[0];
    assert_eq!(label(doc(&dest), one), "Alpha");
    let original = corners(source.s.document().unwrap(), source.a);
    assert!(same_corners(corners(doc(&dest), one), original), "the first paste is where the shapes were");
    // The offer is still there: the same copy, pasted again, steps right and down, with the one master it brought.
    let masters = doc(&dest).masters.len();
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Shapes(&first)).unwrap(), Received::Local);
    let two = ids_of(&run(&mut dest, "edit.paste", json!({})))[0];
    let step = paste_step(doc(&dest), 1);
    let stepped = original.map(|p| (p.0 + step, p.1 - step));
    assert!(same_corners(corners(doc(&dest), two), stepped), "{:?}", corners(doc(&dest), two));
    assert_eq!(doc(&dest).masters.len(), masters);
}

/// A system paste is of what the system clipboard holds: another program's newer content is never covered by an older copy of the session's, and a copy that
/// never reached the system clipboard does not stand in for it.
#[test]
fn a_system_paste_takes_what_the_system_clipboard_holds() {
    let mut source = Fixture::build();
    run(&mut source.s, "edit.copy", json!({"ids": [source.a]}));
    let first = fragment_of(&source.s);
    let mut dest = blank_session();
    drop_shape(&mut dest, "pentagon", 4.0, 4.0);
    run(&mut dest, "edit.copy", json!({"ids": [1]}));
    publish(&mut dest);
    assert!(dest.holds_published_copy());
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Own).unwrap(), Received::Local, "what this program wrote is there still");
    // A copy only of the session's (the control channel's, say): the system clipboard still holds the earlier one, and a system paste gives that.
    run(&mut dest, "edit.copy", json!({"ids": [1]}));
    assert!(!dest.holds_published_copy(), "what the system clipboard holds is not this copy");
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Shapes(&first)).unwrap(), Received::Replaced);
    assert!(dest.holds_published_copy());
    let made = ids_of(&run(&mut dest, "edit.paste", json!({})))[0];
    assert_eq!(label(doc(&dest), made), "Alpha");
    // A copy offered and not taken: the same.
    run(&mut dest, "edit.copy", json!({"ids": [1]}));
    let failed = fragment_of(&dest);
    dest.clipboard_offered(&failed).expect("a fragment");
    assert!(!dest.holds_published_copy());
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Shapes(&first)).unwrap(), Received::Replaced);
    // Something else there, or nothing, is what a system paste would give: no shapes. No system clipboard at all leaves the session's own.
    run(&mut dest, "edit.copy", json!({"ids": [1]}));
    publish(&mut dest);
    assert!(dest.holds_published_copy());
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Other).unwrap(), Received::Stale);
    assert!(!dest.holds_published_copy(), "something else there is not the published copy");
    run(&mut dest, "edit.copy", json!({"ids": [1]}));
    publish(&mut dest);
    assert!(dest.holds_published_copy(), "the copy is published again");
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Empty).unwrap(), Received::Stale);
    assert!(!dest.holds_published_copy(), "nothing there is not the published copy");
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Unavailable).unwrap(), Received::Local);
    let before = snapshot(&dest);
    assert!(dest.receive_clipboard(ClipboardOffer::Unreadable("it did not answer in time")).is_err());
    assert_unchanged(&dest, &before, "a clipboard that did not answer");
}

/// A new or an opened drawing starts with no copy: the system clipboard is read again, whoever wrote what it holds.
#[test]
fn a_copy_comes_with_the_system_clipboard_into_a_new_drawing() {
    let mut s = blank_session();
    drop_shape(&mut s, "hexagon", 3.0, 3.0);
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let own = publish(&mut s);
    run(&mut s, "file.new", json!({}));
    assert!(s.clipboard().is_none() && !s.holds_published_copy());
    assert!(s.receive_clipboard(ClipboardOffer::Own).is_err(), "there is no copy that stands in for what was written");
    assert_eq!(s.receive_clipboard(ClipboardOffer::Other).unwrap(), Received::Stale);
    assert_eq!(s.receive_clipboard(ClipboardOffer::Shapes(&own)).unwrap(), Received::Replaced);
    assert!(s.holds_published_copy());
    assert_eq!(ids_of(&run(&mut s, "edit.paste", json!({}))).len(), 1);
}

/// A copy the shapes format cannot carry (an embedded object only its drawing's file keeps) goes to the system clipboard as a marker of that copy: the session
/// pastes it as before, and another program is told it stayed.
#[test]
fn a_copy_that_cannot_leave_stays_with_its_program_and_is_pasted_there() {
    let object = ForeignData {
        attrs: diacraft_doc::RawAttrs::from_pairs([("ForeignType", "Object")]),
        rel_id: Some(Arc::from("rId7")),
        ..ForeignData::default()
    };
    let shape =
        ShapeBuilder::new(1).kind(ShapeType::Foreign).foreign(object).cell("PinX", "3").cell("PinY", "3").cell("Width", "1").cell("Height", "1");
    let mut s = session_on(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build());
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let made = s.clipboard_fragment().unwrap().unwrap();
    assert!(made.not_carried.as_deref().is_some_and(|why| why.contains("embedded object")), "{:?}", made.not_carried);
    s.clipboard_offered(&made.fragment).expect("a fragment");
    s.clipboard_published(&made.fragment).expect("a fragment");
    assert_eq!(s.receive_clipboard(ClipboardOffer::Own).unwrap(), Received::Local);
    assert_eq!(s.receive_clipboard(ClipboardOffer::Shapes(&made.fragment)).unwrap(), Received::Local);
    assert_eq!(ids_of(&run(&mut s, "edit.paste", json!({}))).len(), 1);
    let mut other = blank_session();
    let before = snapshot(&other);
    let e = other.receive_clipboard(ClipboardOffer::Shapes(&made.fragment)).expect_err("it stayed");
    assert!(e.to_string().contains("did not leave"), "{e}");
    assert_unchanged(&other, &before, "a marker");
    // Two copies that stay are told apart: the first's marker is no longer the session's copy once a second was made.
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let second = s.clipboard_fragment().unwrap().unwrap();
    assert_ne!(second.fragment, made.fragment);
}

#[test]
fn what_cannot_be_read_changes_neither_the_drawing_nor_the_clipboard() {
    let mut source = Fixture::build();
    let ids = source.ids();
    run(&mut source.s, "edit.copy", json!({"ids": ids}));
    let good = fragment_of(&source.s);
    let mut dest = destination();
    run(&mut dest, "edit.copy", json!({"ids": [1]}));
    publish(&mut dest);
    let before = snapshot(&dest);
    let own = fragment_of(&dest);
    let mut newer = good.clone();
    newer[8] = 3;
    let mut damaged = good.clone();
    let last = damaged.len() - 3;
    damaged[last] ^= 1;
    for (what, bytes, words) in [
        ("newer", newer.as_slice(), "newer"),
        ("cut short", &good[..good.len() / 2], "cut short"),
        ("damaged", damaged.as_slice(), "damaged"),
        ("not shapes", b"hello".as_slice(), "not DiaCraft shapes"),
    ] {
        let e = dest.receive_clipboard(ClipboardOffer::Shapes(bytes)).expect_err(what);
        let EngineError::Failed { msg, .. } = &e else { panic!("{what}: {e:?}") };
        assert!(msg.contains(words), "{what}: {msg}");
        assert_unchanged(&dest, &before, what);
        assert_eq!(fragment_of(&dest), own, "{what}: the clipboard is the session's own still");
    }
    // Windows may hand back padding after the shapes.
    let mut padded = good.clone();
    padded.extend([0_u8; 37]);
    assert_eq!(dest.receive_clipboard(ClipboardOffer::Shapes(&padded)).unwrap(), Received::Replaced);
    assert_eq!(ids_of(&run(&mut dest, "edit.paste", json!({}))).len(), 4);
}

#[test]
fn an_offer_or_a_publish_of_bytes_that_are_no_fragment_says_why() {
    let mut s = blank_session();
    let offered = s.clipboard_offered(b"hello").expect_err("bytes that are no fragment");
    assert!(offered.to_string().contains("not DiaCraft shapes"), "{offered}");
    let published = s.clipboard_published(b"hello").expect_err("bytes that are no fragment");
    assert!(published.to_string().contains("not DiaCraft shapes"), "{published}");
}

#[test]
fn what_was_pasted_is_saved_and_read_again_in_each_format() {
    let dir = Dir::new();
    let picture = write_picture(&dir, "p.png", 70);
    let mut source = Fixture::build();
    let shown = id_of(&run(&mut source.s, "insert.picture", json!({"path": picture, "x": 8.0, "y": 2.0})));
    let mut ids = source.ids().to_vec();
    ids.push(shown);
    run(&mut source.s, "edit.copy", json!({"ids": ids}));
    let shapes = fragment_of(&source.s);
    let mut with_master = session_on(with_resources());
    run(&mut with_master, "edit.copy", json!({"ids": [1]}));
    let instance = fragment_of(&with_master);
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut dest = destination();
        let made = ids_of(&paste_from(&mut dest, &shapes));
        let boxy = ids_of(&paste_from(&mut dest, &instance))[0];
        let path = dir.path(&format!("pasted.{ext}"));
        run(&mut dest, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        let d = doc(&again);
        let all = d.page(1).unwrap().shapes.len();
        assert_eq!(all, 6 + made.len() + 1, "{ext}");
        let labels: BTreeSet<String> = d.page(1).unwrap().shapes.iter().map(|s| label(d, s.id)).collect();
        assert!(labels.contains("Alpha") && labels.contains("Ünïcødé ✓"), "{ext}: {labels:?}");
        let pictures = d.page(1).unwrap().shapes.iter().filter(|s| s.foreign.as_ref().is_some_and(|f| f.picture.is_some())).count();
        assert_eq!(pictures, 1, "{ext}: the picture");
        let _ = boxy;
    }
}

/// The definition's `UniqueID` as the master holds it, and the `USE` that names it with its letters in the other case.
const DEFINITION_GUID: &str = "{ABCDEF01-2345-6789-ABCD-EF0123456789}";
const DEFINITION_USE: &str = "USE({abcdef01-2345-6789-abcd-ef0123456789})";

/// A drawing whose shape 1 is no master's instance and names master 7 by `USE` of its `UniqueID`; master 7 names master 8 by `USE` of its name, in other letter case. Nothing names master 9.
fn named_by_use() -> Document {
    let named =
        |id: u32, row: &str, formula: &str| ShapeBuilder::new(id).row_formula("User", None, diacraft_doc::RowKey::name(row), "Value", formula, "254");
    let mut d = DocBuilder::new()
        .master(7, MasterBuilder::new().name("Data Graphic").shape(named(5, "visDGUseMaster", "USE(\"text CALLOUT\")")))
        .master(8, MasterBuilder::new().name("Text callout").shape(ShapeBuilder::new(5).cell("Width", "1")))
        .master(9, MasterBuilder::new().name("Named by nothing").shape(ShapeBuilder::new(5).cell("Width", "1")))
        .page(
            1,
            PageBuilder::new()
                .shape(named(1, "visDGDisplayFormat", DEFINITION_USE).cell("PinX", "3").cell("PinY", "3").cell("Width", "1").cell("Height", "1")),
        )
        .build();
    let mut definition = (**d.masters.get(0).unwrap()).clone();
    definition.unique_id = Some(Arc::from(DEFINITION_GUID));
    d.masters.set(0, Arc::new(definition)).unwrap();
    d
}

/// A master that only a `USE` names, by a `UniqueID` in braces or by a name and in any letter case, goes with the copy, and so do the masters it names the same way
/// A master nothing names stays behind.
#[test]
fn a_master_only_a_use_names_goes_with_the_copy_in_any_letter_case() {
    let mut source = session_on(named_by_use());
    run(&mut source, "edit.copy", json!({"ids": [1]}));
    let bytes = fragment_of(&source);
    let mut dest = blank_session();
    let made = ids_of(&paste_from(&mut dest, &bytes))[0];
    let d = doc(&dest);
    let names: BTreeSet<&str> = d.masters.iter().filter_map(|m| m.name_u.as_deref()).collect();
    assert_eq!(names, BTreeSet::from(["Data Graphic", "Text callout"]));
    assert!(d.masters.iter().any(|m| m.unique_id.as_deref() == Some(DEFINITION_GUID)), "the definition keeps its UniqueID");
    let shape = d.shape(&d.find_shape(Owner::Page(1), made).unwrap()).unwrap();
    let row = shape.sheet.section(&SectionKey::new("User", None)).unwrap().row(&diacraft_doc::RowKey::name("visDGDisplayFormat")).unwrap();
    assert_eq!(row.cells.get("Value").and_then(|c| c.formula.text()), Some(DEFINITION_USE), "the formula that names it is as it was");
}
