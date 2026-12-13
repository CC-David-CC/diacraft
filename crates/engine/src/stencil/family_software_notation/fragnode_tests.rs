//! The Alternative fragment as a list of Interaction operands and the Node's keyword member (M4).
//! Every test reads a real drop through the commands a person or a program uses, and reads it again from a saved `.vsdx` and `.odg`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef, TextPart};
use serde_json::{Value, json};

use crate::Session;

/// An inch of a millimetre.
const MM: f64 = 1.0 / 25.4;

/// The guard of an operand, as it is dropped.
const GUARD: &str = "[condition]";

/// The keyword of a node, as it is dropped: DiaCraft writes guillemets for the reference's double angle brackets.
const KEYWORD: &str = "\u{ab}device/environment\u{bb}";

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// Drops `master` of `stencil` on page 1 with its middle at (`x`, `y`) inches and answers its ID.
fn drop_at(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let made = run(s, "shape.drop", json!({"stencil": stencil, "master": master, "x": x, "y": y, "page": 1}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// A number a cell of the shape `id` reads, its own or its master's.
fn number(doc: &Document, id: u32, name: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(name))
        .and_then(|r| r.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("no number in {name} of shape {id}"))
}

/// What the formula `condition` says of the shape `id`.
fn holds(s: &mut Session, id: u32, condition: &str) -> bool {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let answer = run(s, "sheet.evaluate", json!({"id": id, "page": page, "formula": format!("IF({condition},1,0)")}));
    answer["value"].as_f64().is_some_and(|v| v > 0.5)
}

/// The characters the shape `id` shows: its own text, or its master's.
fn words(doc: &Document, id: u32) -> String {
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    let res = Resolver::new(doc);
    let text = doc
        .shape(&at)
        .unwrap()
        .text
        .clone()
        .or_else(|| res.master_step(&at).ok().flatten().and_then(|step| res.shape(&step.shape).and_then(|master| master.text.clone())));
    text.iter()
        .flat_map(|t| t.parts.iter())
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            _ => None,
        })
        .collect()
}

/// The `ID`s of the members of the group `id`.
fn members(doc: &Document, id: u32) -> Vec<u32> {
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    doc.shape(&at).unwrap().children.iter().map(|m| m.id).collect()
}

/// The `ID` of the member of the group `id` that shows `text`.
fn member_with(doc: &Document, id: u32, text: &str) -> Option<u32> {
    members(doc, id).into_iter().find(|m| words(doc, *m) == text)
}

/// What `list.info` says of the shape `id`.
fn list_info(s: &mut Session, id: u32) -> Value {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(s, "list.info", json!({"id": id, "page": page}))
}

fn items_of(s: &mut Session, id: u32) -> Vec<u32> {
    list_info(s, id)["items"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

/// A box of a shape that is not turned: left, bottom, right, top, in inches.
fn bounds(doc: &Document, id: u32) -> (f64, f64, f64, f64) {
    let (x, y) = (number(doc, id, "PinX") - number(doc, id, "LocPinX"), number(doc, id, "PinY") - number(doc, id, "LocPinY"));
    (x, y, x + number(doc, id, "Width"), y + number(doc, id, "Height"))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4
}

/// The folder of a test's files, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-fragnode-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The drawing saved as `name` and opened again.
fn saved_and_opened(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({"path": path}));
    let mut again = Session::new();
    run(&mut again, "file.open", json!({"path": path}));
    again
}

// ---- the alternative fragment ---------------------------------------------------------------------------------------------------------

/// What is true of a freshly dropped Alternative fragment `id`, and again after it is read from a file: a 75 × 56.21 mm list holding two Interaction operands, each 75 × 25 mm with
/// "[condition]", stacked under a header of 6.21 mm that holds "alt".
fn is_a_list_of_two_operands(s: &mut Session, id: u32, what: &str) -> Result<(), String> {
    let info = list_info(s, id);
    if info["laid"] != json!(true) {
        return Err(format!("{what}: DiaCraft does not lay the list out: {info}"));
    }
    let items = items_of(s, id);
    if items.len() != 2 {
        return Err(format!("{what}: the list holds {} operands, wanted 2", items.len()));
    }
    let doc = s.document().unwrap();
    let (left, bottom, right, top) = bounds(doc, id);
    if !(near(right - left, 75.0 * MM) && near(top - bottom, 56.21 * MM)) {
        return Err(format!("{what}: the fragment is {} x {} mm", (right - left) / MM, (top - bottom) / MM));
    }
    let mut under = top - 6.21 * MM;
    for (place, item) in items.iter().enumerate() {
        if words(doc, *item) != GUARD {
            return Err(format!("{what}: operand {place} shows {:?}", words(doc, *item)));
        }
        let (l, b, r, t) = bounds(doc, *item);
        if !(near(l, left) && near(r, right) && near(t, under) && near(t - b, 25.0 * MM)) {
            return Err(format!(
                "{what}: operand {place} spans x {}..{} mm and y {}..{} mm in a fragment of x {}..{} with its top at {}",
                l / MM,
                r / MM,
                b / MM,
                t / MM,
                left / MM,
                right / MM,
                top / MM
            ));
        }
        under = b;
    }
    if !near(under, bottom) {
        return Err(format!("{what}: the operands end at {} mm, the fragment at {} mm", under / MM, bottom / MM));
    }
    if words(doc, id) != "alt" {
        return Err(format!("{what}: the fragment's own words are {:?}", words(doc, id)));
    }
    Ok(())
}

#[test]
fn a_dropped_alternative_fragment_is_a_list_that_holds_two_interaction_operands_under_its_tag() {
    let mut s = session();
    let id = drop_at(&mut s, "uml-sequence", "uml-sequence.alternative-fragment", 4.0, 5.0);
    is_a_list_of_two_operands(&mut s, id, "a drop").unwrap();
    // The figure is the frame and its tag, as the Loop, Optional and Other fragment's is.
    assert_eq!(members(s.document().unwrap(), id).len(), 2, "the frame and the tag");
    // The operator stands in the tag: the top left, within the header.
    let tag =
        "AND(TxtPinX-TxtLocPinX>=-0.001,TxtPinX-TxtLocPinX+TxtWidth<=0.8,TxtPinY-TxtLocPinY+TxtHeight>=Height-0.001,TxtPinY-TxtLocPinY>=Height-0.26)";
    assert!(holds(&mut s, id, tag), "alt stands in the tag");
}

#[test]
fn each_operands_guard_stands_inside_the_operand_at_its_top_left() {
    let mut s = session();
    let id = drop_at(&mut s, "uml-sequence", "uml-sequence.alternative-fragment", 4.0, 5.0);
    let lone = drop_at(&mut s, "uml-sequence", "uml-sequence.interaction-operand", 4.0, 2.0);
    let mut operands = items_of(&mut s, id);
    operands.push(lone);
    let inside = "AND(TxtPinX-TxtLocPinX>=-0.001,TxtPinY-TxtLocPinY+TxtHeight<=Height+0.001,TxtPinY-TxtLocPinY>=Height*0.5,TxtPinX-TxtLocPinX+TxtWidth<=Width*0.5+0.001)";
    for operand in operands {
        assert!(holds(&mut s, operand, inside), "the guard of operand {operand} is inside it at its top left");
    }
}

#[test]
fn an_interaction_operand_dropped_on_the_fragment_joins_it_and_the_fragment_grows_by_its_height() {
    let mut s = session();
    let id = drop_at(&mut s, "uml-sequence", "uml-sequence.alternative-fragment", 4.0, 5.0);
    let (_, bottom, _, top) = bounds(s.document().unwrap(), id);
    // Dropped with its middle in the lower operand: it joins the list at its end.
    let third = drop_at(&mut s, "uml-sequence", "uml-sequence.interaction-operand", 4.0, bottom + 2.0 * MM);
    assert_eq!(items_of(&mut s, id).len(), 3);
    assert_eq!(items_of(&mut s, id).last(), Some(&third));
    let doc = s.document().unwrap();
    let (left, now_bottom, right, now_top) = bounds(doc, id);
    assert!(near(now_top, top), "the top edge stays");
    assert!(near(now_top - now_bottom, (6.21 + 75.0) * MM), "{} mm", (now_top - now_bottom) / MM);
    let (l, b, r, _) = bounds(doc, third);
    assert!(near(l, left) && near(r, right) && near(b, now_bottom), "the new operand is as wide as the fragment, at its foot");
}

/// The owner's ruling (a): the fragment is as tall as its header and operands. A drag of its top or bottom edge snaps back and moves nothing, and an operand made taller makes the fragment
/// taller, downwards.
#[test]
fn a_drag_of_the_fragments_top_or_bottom_edge_snaps_back_and_a_taller_operand_makes_it_taller() {
    let mut s = session();
    let id = drop_at(&mut s, "uml-sequence", "uml-sequence.alternative-fragment", 4.0, 5.0);
    let was = bounds(s.document().unwrap(), id);
    let (left, bottom, right, top) = was;
    for (what, y, height) in [
        ("the top edge up", bottom, top - bottom + 0.5),
        ("the top edge down", bottom, top - bottom - 0.5),
        ("the bottom edge down", bottom - 0.5, top - bottom + 0.5),
    ] {
        run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": left, "y": y, "width": right - left, "height": height}));
        let now = bounds(s.document().unwrap(), id);
        assert!(near(now.1, was.1) && near(now.3, was.3) && near(now.0, was.0) && near(now.2, was.2), "{what}: {now:?}, was {was:?}");
    }
    let lower = items_of(&mut s, id)[1];
    let (l, b, r, t) = bounds(s.document().unwrap(), lower);
    run(&mut s, "shape.resize", json!({"id": lower, "page": 1, "x": l, "y": b - 10.0 * MM, "width": r - l, "height": t - b + 10.0 * MM}));
    let now = bounds(s.document().unwrap(), id);
    assert!(near(now.3, top), "the top edge stays: {now:?}");
    assert!(near(now.1, bottom - 10.0 * MM), "10 mm taller: {} mm", (now.3 - now.1) / MM);
}

#[test]
fn the_resize_list_handle_widens_the_fragment_and_its_operands() {
    let mut s = session();
    let id = drop_at(&mut s, "uml-sequence", "uml-sequence.alternative-fragment", 4.0, 5.0);
    let (left, ..) = bounds(s.document().unwrap(), id);
    run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "dx": 20.0 * MM, "dy": 0.0}));
    let items = items_of(&mut s, id);
    let doc = s.document().unwrap();
    assert!(near(number(doc, id, "Width"), 95.0 * MM), "{} mm", number(doc, id, "Width") / MM);
    assert!(near(bounds(doc, id).0, left), "the left edge stays");
    for item in items {
        assert!(near(number(doc, item, "Width"), 95.0 * MM), "operand {item}: {} mm", number(doc, item, "Width") / MM);
    }
}

#[test]
fn an_alternative_fragment_reads_back_from_vsdx_and_odg_with_its_operands() {
    for name in ["f.vsdx", "f.odg"] {
        let mut s = session();
        let id = drop_at(&mut s, "uml-sequence", "uml-sequence.alternative-fragment", 4.0, 5.0);
        let dir = Dir::new();
        let mut again = saved_and_opened(&mut s, &dir, name);
        let found = again
            .document()
            .unwrap()
            .pages
            .get(0)
            .unwrap()
            .shapes
            .iter()
            .map(|shape| shape.id)
            .find(|shape| *shape == id)
            .unwrap_or_else(|| panic!("{name}: no shape {id}"));
        is_a_list_of_two_operands(&mut again, found, name).unwrap();
    }
}

// ---- the node's keyword ------------------------------------------------------------------------------------------------------------------

const NODES: [(&str, &str); 2] = [("uml-deployment.node", "Node"), ("uml-deployment.node-instance", "Node Instance")];

/// Whether the node `id` shows its keyword over its name (`shown`), or hides it and stands its name at the top of the front face.
fn keyword_is(s: &mut Session, id: u32, shown: bool, what: &str) -> Result<(), String> {
    let doc = s.document().unwrap();
    let keyword = member_with(doc, id, KEYWORD).ok_or_else(|| format!("{what}: no member shows {KEYWORD:?}"))?;
    let hidden = number(doc, keyword, "HideText") > 0.5;
    if hidden == shown {
        return Err(format!("{what}: the keyword is {}", if hidden { "hidden" } else { "shown" }));
    }
    // The front face is 3.175 mm under the top of the box. The name's block starts there with no keyword, and a keyword line (7.06 mm) lower with one.
    let top = "TxtPinY-TxtLocPinY+TxtHeight";
    let want = if shown { "Height-0.403" } else { "Height-0.125" };
    if !holds(s, id, &format!("ABS({top}-({want}))<0.003")) {
        return Err(format!("{what}: the name does not stand {} the keyword", if shown { "under" } else { "in the place of" }));
    }
    Ok(())
}

#[test]
fn a_dropped_node_shows_the_keyword_member_over_its_name() {
    for (master, name) in NODES {
        let mut s = session();
        let id = drop_at(&mut s, "uml-deployment", master, 4.0, 5.0);
        keyword_is(&mut s, id, true, name).unwrap();
        // A Node's words start with "Node", a Node Instance's end with it ("name : Node", `keywords_tests`).
        assert!(words(s.document().unwrap(), id).contains("Node"), "{name}: the shape's own words are its name");
        let doc = s.document().unwrap();
        let keyword = member_with(doc, id, KEYWORD).unwrap();
        // The keyword line is a strip across the top of the front face, as wide as the face (M4: a member of the node).
        let (width, height) = (number(doc, id, "Width"), number(doc, id, "Height"));
        assert!(near(number(doc, keyword, "Width"), width - 3.175 * MM), "{name}: {} mm", number(doc, keyword, "Width") / MM);
        assert!(number(doc, keyword, "PinY") < height - 3.175 * MM, "{name}: under the top face");
    }
}

#[test]
fn show_stereotype_hides_the_nodes_keyword_and_shows_it_again() {
    for (master, name) in NODES {
        let mut s = session();
        let id = drop_at(&mut s, "uml-deployment", master, 4.0, 5.0);
        let item = |s: &mut Session| {
            let answer = run(s, "shape.actions", json!({"id": id, "page": 1}));
            answer["items"]
                .as_array()
                .unwrap()
                .iter()
                .find(|i| i["label"] == "Show Stereotype")
                .cloned()
                .unwrap_or_else(|| panic!("{name}: no Show Stereotype"))
        };
        assert_eq!(item(&mut s)["checked"], json!(true), "{name}: ticked on drop");
        run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Stereotype"}));
        assert_eq!(item(&mut s)["checked"], json!(false), "{name}: not ticked after the click");
        keyword_is(&mut s, id, false, name).unwrap();
        run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Stereotype"}));
        assert_eq!(item(&mut s)["checked"], json!(true), "{name}");
        keyword_is(&mut s, id, true, name).unwrap();
    }
}

#[test]
fn a_node_reads_back_from_vsdx_and_odg_with_its_keyword_shown_or_hidden() {
    for file in ["n.vsdx", "n.odg"] {
        for shown in [true, false] {
            let mut s = session();
            let id = drop_at(&mut s, "uml-deployment", "uml-deployment.node", 4.0, 5.0);
            if !shown {
                run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Stereotype"}));
            }
            let dir = Dir::new();
            let mut again = saved_and_opened(&mut s, &dir, file);
            keyword_is(&mut again, id, shown, &format!("{file}, shown {shown}")).unwrap();
            // The item still works in the drawing that was read back: the keyword follows it.
            let page = again.document().unwrap().pages.get(0).unwrap().id;
            run(&mut again, "shape.run_action", json!({"id": id, "page": page, "row": "Stereotype"}));
            keyword_is(&mut again, id, !shown, &format!("{file}, toggled after the reopen")).unwrap();
        }
    }
}
