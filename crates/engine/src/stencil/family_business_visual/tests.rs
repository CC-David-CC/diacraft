//! The tests of the Business visual stencils: the inventory and the units (SV1, SV2 of each spec), every master's M20 vectors, the Business Model Canvas left out, the data-driven bar
//! graphs and pie chart, the topic commands, the marks that ride on a shape and the notes' colour. Every test drives the public commands.

mod vectors;

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, CellName, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};
use vectors::VECTORS;

use crate::Session;

/// One master's vectors, from its M20 lines and its stencil's order table.
pub(super) struct Vector {
    pub stencil: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    /// The reference's universal name: the import key.
    pub reference: &'static str,
    pub size_mm: Option<(f64, f64)>,
    pub line_mm: Option<f64>,
    pub points: Option<usize>,
    pub first_point: Option<(f64, f64)>,
    /// The Shape Data rows by label (or by name where a row has no label), with whether each is hidden.
    pub data: &'static [(&'static str, bool)],
    pub menu: &'static [&'static str],
    /// Text size in points and the horizontal and vertical alignment codes.
    pub text: Option<(f64, u8, u8)>,
    pub handles: Option<usize>,
    pub layer: Option<&'static str>,
}

const MM_PER_INCH: f64 = 25.4;
/// Where a test drops a shape: its centre, in page inches.
const AT: (f64, f64) = (4.0, 5.0);
/// The stencils in the order the family lists them, with how many masters each lists.
const STENCILS: [(&str, &str, usize); 9] = [
    ("brainstorming", "Brainstorming Shapes", 5),
    ("legend", "Legend Shapes", 24),
    ("business-frameworks", "Business Frameworks", 10),
    ("sticky-notes", "Sticky Notes", 12),
    ("charting", "Charting Shapes", 40),
    ("marketing", "Marketing Diagrams", 30),
    ("cycle", "Cycle Diagram Shapes", 20),
    ("matrix", "Matrix Diagram Shapes", 15),
    ("pyramid", "Pyramid Shapes", 11),
];

/// A master's vector that DiaCraft does not meet, with the reason (each is a named difference, not a slip).
const DIFFERENCES: [(&str, &str); 3] = [
    // Right-Angle, Straight and Curved Connector and Reset Connector are the window's connector rows: no Actions row of a routed connector holds them.
    ("brainstorming.dynamic-connector", "menu"),
    ("brainstorming.association-line", "menu"),
    ("marketing.dynamic-connector", "menu"),
];

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A new drawing in `units` ("us" or "metric").
fn drawing(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    s
}

fn drop_at(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The cell of a shape on page 1 as a number, held or inherited, in the model's own unit (inches, radians).
fn held(s: &Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

fn cell(s: &Session, id: u32, name: &str) -> f64 {
    held(s, id, &CellAddr::direct(name)).unwrap_or(f64::NAN)
}

/// The shape that holds the words of `id`: itself, or the last member of a group whose typing goes to a member.
fn holder(s: &Session, id: u32) -> u32 {
    if held(s, id, &CellAddr::direct("IsTextEditTarget")) != Some(0.0) {
        return id;
    }
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).and_then(|shape| shape.children.iter().next_back().map(|m| m.id)).unwrap_or(id)
}

/// The members of a group, by the name its master gives each, with their ids: an instance's member holds no name of its own.
fn members(s: &Session, id: u32) -> Vec<(String, u32)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    let master = shape.master.and_then(|m| doc.master(m)).unwrap();
    let names: Vec<String> = master.shapes.iter().next().unwrap().children.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect();
    names.into_iter().zip(shape.children.iter().map(|m| m.id)).collect()
}

/// The labels of the shape's own menu items, in order.
fn menu(s: &mut Session, id: u32) -> Vec<String> {
    let items = run(s, "shape.actions", json!({"id": id, "page": 1}));
    items["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_owned()).collect()
}

/// What differs between a drop of the master and its vectors, in words.
fn differences(v: &Vector) -> Vec<String> {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, v.id, AT);
    let mut wrong = Vec::new();
    let skip = |what: &str| DIFFERENCES.iter().any(|(m, w)| *m == v.id && *w == what);
    let mut say = |what: &str, got: Value, want: Value| {
        if !skip(what) {
            wrong.push(format!("{}: {what}: got {got}, expected {want}", v.id));
        }
    };
    if let Some((mw, mh)) = v.size_mm {
        let (gw, gh) = (cell(&s, id, "Width") * MM_PER_INCH, cell(&s, id, "Height") * MM_PER_INCH);
        if !gw.is_finite() || !gh.is_finite() || (gw - mw).abs() > 0.001 || (gh - mh).abs() > 0.001 {
            say("size mm", json!([gw, gh]), json!([mw, mh]));
        }
    }
    if let Some(mm) = v.line_mm {
        let long = (cell(&s, id, "EndX") - cell(&s, id, "BeginX")).hypot(cell(&s, id, "EndY") - cell(&s, id, "BeginY")) * MM_PER_INCH;
        if !long.is_finite() || (long - mm).abs() > 0.01 {
            say("length mm", json!(long), json!(mm));
        }
    }
    if let Some(count) = v.points {
        let points = crate::draw::connection_points(s.document().unwrap(), 1, id);
        if points.len() != count {
            say("connection points", json!(points.len()), json!(count));
        }
        if let (Some((fx, fy)), Some(first)) = (v.first_point, points.first()) {
            let (w, h) = (cell(&s, id, "Width"), cell(&s, id, "Height"));
            let (x0, y0) = (AT.0 - w / 2.0, AT.1 - h / 2.0);
            let got = ((first.x - x0) / w, (first.y - y0) / h);
            if (got.0 - fx).abs() > 0.0015 || (got.1 - fy).abs() > 0.0015 {
                say("first point", json!([got.0, got.1]), json!([fx, fy]));
            }
        }
    }
    if !v.data.is_empty() {
        let fields = run(&mut s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
        let got: Vec<(String, bool)> = fields["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                let label = f["label"].as_str().unwrap_or("");
                let name = if label.is_empty() { f["row"].as_str().or_else(|| f["name"].as_str()).unwrap_or("") } else { label };
                (name.to_owned(), f["hidden"].as_bool().or_else(|| f["invisible"].as_bool()).unwrap_or(false))
            })
            .collect();
        let want: Vec<(String, bool)> = v.data.iter().map(|(l, h)| ((*l).to_owned(), *h)).collect();
        if got != want {
            say("shape data", json!(got), json!(want));
        }
    }
    if !v.menu.is_empty() {
        let got = menu(&mut s, id);
        if got != v.menu {
            say("menu", json!(got), json!(v.menu));
        }
    }
    if let Some((pt, across, down)) = v.text {
        let words = holder(&s, id);
        let size = held(&s, words, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).map(|inches| inches * 72.0);
        if size.is_none_or(|got| (got - pt).abs() > 0.01) {
            say("text size pt", json!(size), json!(pt));
        }
        let horizontal = held(&s, words, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")).unwrap_or(1.0);
        let vertical = held(&s, words, &CellAddr::direct("VerticalAlign")).unwrap_or(1.0);
        if (horizontal - f64::from(across)).abs() > 0.5 || (vertical - f64::from(down)).abs() > 0.5 {
            say("alignment", json!([horizontal, vertical]), json!([across, down]));
        }
    }
    if let Some(count) = v.handles {
        let controls = run(&mut s, "shape.controls", json!({"id": id, "page": 1}));
        let got = controls["handles"].as_array().map_or(0, Vec::len);
        if got != count {
            say("control handles", json!(got), json!(count));
        }
    }
    if let Some(layer) = v.layer {
        let layers = run(&mut s, "layer.list", json!({"page": 1}));
        let on = layers.to_string();
        if !on.contains(layer) {
            say("layer", json!(on), json!(layer));
        }
    }
    wrong
}

#[test]
fn every_master_drops_as_its_vectors_say_on_a_metric_page() {
    let wrong: Vec<String> = VECTORS.iter().flat_map(differences).collect();
    assert!(wrong.is_empty(), "{} differences:\n{}", wrong.len(), wrong.join("\n"));
}

/// The masters a stencil lists, in order: id and name.
fn listing(s: &mut Session, stencil: &str) -> Vec<(String, String)> {
    run(s, "stencil.open", json!({"id": stencil}));
    let answer = run(s, "stencil.list", json!({}));
    let found = answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is not listed"));
    found["masters"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap().to_owned(), m["name"].as_str().unwrap().to_owned())).collect()
}

#[test]
fn sv1_each_stencil_lists_its_specs_masters_in_order_under_its_folder_and_shows_them_all() {
    let mut want: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for v in &VECTORS {
        want.entry(v.stencil).or_default().push((v.id.to_owned(), v.name.to_owned()));
    }
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for (stencil, title, count) in STENCILS {
        let listed = listing(&mut s, stencil);
        if listed.len() != count || Some(&listed) != want.get(stencil) {
            wrong.push(format!("{stencil}: {listed:?}"));
        }
        let spec = crate::stencil::builtin_stencil(stencil).unwrap();
        assert_eq!(spec.name, title);
        let folder =
            if ["brainstorming", "legend", "business-frameworks", "sticky-notes"].contains(&stencil) { "brainstorming" } else { "charts-graphs" };
        assert_eq!(spec.folder.id, folder, "{stencil}'s folder");
        assert_eq!(spec.category(), "Business", "{stencil}'s category");
        assert_eq!(spec.shown_masters(), count, "{stencil}: no master is hidden");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sv1_a_search_finds_each_master_by_its_name_and_its_import_key_and_the_key_maps_to_it() {
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for v in &VECTORS {
        for key in [v.name, v.reference] {
            let found = run(&mut s, "stencil.search", json!({"text": key}));
            if !found.to_string().contains(v.id) {
                wrong.push(format!("{}: a search for {key:?} misses it", v.id));
            }
        }
        let by_key = crate::stencil::find_master_in(crate::stencil::builtin_stencil(v.stencil).unwrap(), v.reference).map(|m| m.id);
        if by_key != Some(v.id) {
            wrong.push(format!("{}: the import key {:?} maps to {by_key:?}", v.id, v.reference));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sv2_a_us_drawing_drops_the_masters_of_a_recorded_us_size_at_it_and_every_other_at_its_metric_size() {
    let us: BTreeMap<&str, (f64, f64)> =
        [("brainstorming.main-topic", (2.0, 1.0)), ("brainstorming.topic", (1.25, 0.5)), ("charting.grid", (10.0, 2.0))].into_iter().collect();
    let mut wrong = Vec::new();
    for v in VECTORS.iter().filter(|v| v.size_mm.is_some()) {
        let mut s = drawing("us");
        let id = drop_at(&mut s, v.id, AT);
        let want = us.get(v.id).copied().unwrap_or_else(|| v.size_mm.map(|(w, h)| (w / MM_PER_INCH, h / MM_PER_INCH)).unwrap());
        let got = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        if (got.0 - want.0).abs() > 1e-6 || (got.1 - want.1).abs() > 1e-6 {
            wrong.push(format!("{}: {got:?} for {want:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_business_model_canvas_is_in_no_listing_search_or_drop_and_its_name_maps_to_nothing() {
    let mut s = drawing("metric");
    let listed = listing(&mut s, "business-frameworks");
    assert!(!listed.iter().any(|(id, name)| id.contains("canvas") || name.contains("Canvas")), "{listed:?}");
    let found = run(&mut s, "stencil.search", json!({"text": "Business Model Canvas"}));
    assert!(!found["results"].to_string().to_lowercase().contains("canvas"), "{found}");
    for key in ["business-frameworks.business-model-canvas", "Business Model Canvas"] {
        assert!(crate::stencil::find_master(key).is_none(), "{key} names a master");
        assert!(s.execute("shape.drop", &json!({"master": key, "page": 1, "x": 4.0, "y": 5.0})).is_err(), "{key} drops");
    }
}

#[test]
fn a_master_of_each_stencil_saves_to_vsdx_and_odg_and_reopens_with_its_size() {
    let dir = std::env::temp_dir().join(format!("biz-visual-formats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut wrong = Vec::new();
    for master in [
        "brainstorming.main-topic",
        "legend.done",
        "business-frameworks.pestle-analysis",
        "sticky-notes.yellow",
        "charting.pie-chart",
        "charting.bar-graph-1",
        "marketing.circle-spoke-diagram",
        "cycle.target-segments",
        "matrix.swot-1",
        "pyramid.basic-pyramid",
    ] {
        let Some(spec) = crate::stencil::find_master(master) else { continue };
        for format in ["vsdx", "odg"] {
            let mut s = drawing("metric");
            let id = drop_at(&mut s, spec.id, AT);
            let size = (cell(&s, id, "Width"), cell(&s, id, "Height"));
            let path = dir.join(format!("drawing.{format}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut again = Session::new();
            run(&mut again, "file.open", json!({"path": path}));
            let first = again.document().unwrap().pages.get(0).and_then(|p| p.shapes.iter().next().map(|sh| sh.id)).unwrap();
            let back = (cell(&again, first, "Width"), cell(&again, first, "Height"));
            if (back.0 - size.0).abs() > 1e-6 || (back.1 - size.1).abs() > 1e-6 {
                wrong.push(format!("{master} as {format}: {size:?} reads back {back:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_master_saves_and_reopens_in_the_native_format_with_its_size_and_one_undo_step_a_drop() {
    let dir = std::env::temp_dir().join(format!("biz-visual-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut wrong = Vec::new();
    for v in &VECTORS {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, v.id, AT);
        assert_eq!(s.history().unwrap().undo_len(), 1, "{}: a drop is one step", v.id);
        let size = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        let path = dir.join("drawing.diacraft");
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path": path}));
        let back = (cell(&again, id, "Width"), cell(&again, id, "Height"));
        if (back.0 - size.0).abs() > 1e-9 || (back.1 - size.1).abs() > 1e-9 {
            wrong.push(format!("{}: {size:?} reads back {back:?}", v.id));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The ids of the members of the group `id` whose figure shows: its first `Geometry` section is not hidden.
fn shown(s: &Session, id: u32, prefix: &str) -> Vec<String> {
    members(s, id)
        .into_iter()
        .filter(|(name, _)| name.starts_with(prefix))
        .filter(|(_, member)| held(s, *member, &CellAddr::in_section("Geometry", Some(0), "NoShow")) != Some(1.0))
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn cht_r6_a_new_number_of_bars_redraws_the_bar_graph_in_one_undo_step() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "charting.bar-graph-1", AT);
    assert_eq!(shown(&s, id, "Bar ").len(), 10, "ten bars on a drop");
    let width = cell(&s, id, "Width");
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "NumBars", "value": "4"}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(shown(&s, id, "Bar ").len(), 4, "four bars");
    assert!((cell(&s, id, "Width") - width * 0.4).abs() < 1e-6, "the graph is as wide as its bars");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, id, "Bar ").len(), 10, "the undo gives the ten back");
}

#[test]
fn cht_r6_a_bars_value_sets_its_height_in_the_3_d_bar_graph() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "charting.3-d-bar-graph", AT);
    let bar = members(&s, id).into_iter().find(|(n, _)| n == "Bar 2").unwrap().1;
    let before = cell(&s, bar, "Height");
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "Bar2", "value": "4"}));
    assert!((cell(&s, bar, "Height") - before * 2.0).abs() < 1e-6, "a value of 4 of 5 is twice 2 of 5: {} against {before}", cell(&s, bar, "Height"));
    run(&mut s, "edit.undo", json!({}));
    assert!((cell(&s, bar, "Height") - before).abs() < 1e-9);
}

#[test]
fn cht_r7_a_slice_share_and_the_number_of_slices_redraw_the_pie_in_one_undo_step() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "charting.pie-chart", AT);
    assert_eq!(shown(&s, id, "Slice ").len(), 10);
    let turn = |s: &Session, n: usize| held(s, id, &CellAddr::in_row("User", None, RowKey::name(&format!("Turn{n}")), "Value")).unwrap();
    assert!((turn(&s, 1) - 0.1).abs() < 1e-9, "ten equal slices");
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "Pie1", "value": "100"}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    // 100 of 190: the first slice ends past the half of the turn.
    assert!((turn(&s, 1) - 100.0 / 190.0).abs() < 1e-9, "{}", turn(&s, 1));
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "Slices", "value": "3"}));
    assert_eq!(shown(&s, id, "Slice ").len(), 3);
    assert!((turn(&s, 3) - 1.0).abs() < 1e-9, "three slices make the whole turn");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, id, "Slice ").len(), 10);
    assert!((turn(&s, 1) - 0.1).abs() < 1e-9);
}

#[test]
fn bst_r8_add_subtopic_and_add_peer_topic_drop_a_topic_joined_to_the_parent_in_one_step_each() {
    let mut s = drawing("metric");
    let main = drop_at(&mut s, "brainstorming.main-topic", AT);
    let shapes = |s: &Session| s.document().unwrap().page(1).unwrap().shapes.len();
    let before = shapes(&s);
    let steps = s.history().unwrap().undo_len();
    let row = |s: &mut Session, id: u32, label: &str| {
        let items = run(s, "shape.actions", json!({"id": id, "page": 1}));
        items["items"].as_array().unwrap().iter().find(|i| i["label"] == label).unwrap()["row"].as_str().unwrap().to_owned()
    };
    let sub = row(&mut s, main, "Add Subtopic");
    run(&mut s, "shape.run_action", json!({"id": main, "page": 1, "row": sub}));
    assert_eq!(shapes(&s), before + 2, "a topic and its connector");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    let topic = s
        .document()
        .unwrap()
        .page(1)
        .unwrap()
        .shapes
        .iter()
        .map(|sh| sh.id)
        .filter(|i| *i != main)
        .find(|i| crate::stencil::builtin_of_shape(s.document().unwrap(), 1, *i).is_some_and(|m| m.id == "brainstorming.topic"))
        .unwrap();
    assert!(cell(&s, topic, "PinY") < cell(&s, main, "PinY"), "the subtopic is below");
    let peer = row(&mut s, topic, "Add Peer Topic");
    run(&mut s, "shape.run_action", json!({"id": topic, "page": 1, "row": peer}));
    assert_eq!(shapes(&s), before + 4);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shapes(&s), before);
    // A topic with no parent has no peer to add: refused in words, and nothing changes.
    let lone = drop_at(&mut s, "brainstorming.topic", (1.0, 1.0));
    let (document, steps) = (s.document().unwrap().clone(), s.history().unwrap().undo_len());
    let refused = s.execute("shape.run_action", &json!({"id": lone, "page": 1, "row": peer}));
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(s.history().unwrap().undo_len(), steps);
    assert!(*s.document().unwrap() == document, "a refused command changes nothing");
}

#[test]
fn bst_r8_change_topic_shape_steps_through_the_topics_outlines() {
    let mut s = drawing("metric");
    let topic = drop_at(&mut s, "brainstorming.topic", AT);
    let look = |s: &Session| held(s, topic, &CellAddr::in_row("User", None, RowKey::name("shapelook"), "Value"));
    assert_eq!(look(&s), Some(5.0), "a topic starts with the Line");
    let items = run(&mut s, "shape.actions", json!({"id": topic, "page": 1}));
    let row = items["items"].as_array().unwrap().iter().find(|i| i["label"] == "Change Topic Shape...").unwrap()["row"].as_str().unwrap().to_owned();
    for want in [6.0, 7.0, 1.0, 2.0] {
        run(&mut s, "shape.run_action", json!({"id": topic, "page": 1, "row": row}));
        assert_eq!(look(&s), Some(want));
    }
}

#[test]
fn lgd_r7_a_marks_handle_let_go_on_a_connection_point_makes_the_mark_ride_on_that_shape() {
    let mut s = drawing("us");
    let topic = drop_at(&mut s, "brainstorming.main-topic", (4.0, 5.0));
    let mark = drop_at(&mut s, "legend.star", (1.0, 1.0));
    // The main topic's first point is at the middle of its left side: (3, 5) on the page.
    let corner = (cell(&s, mark, "PinX") - cell(&s, mark, "LocPinX"), cell(&s, mark, "PinY") - cell(&s, mark, "LocPinY"));
    run(&mut s, "shape.move_control", json!({"id": mark, "page": 1, "row": 0, "dx": 3.0 - corner.0, "dy": 5.0 - corner.1}));
    let placed = (cell(&s, mark, "PinX") - cell(&s, mark, "LocPinX"), cell(&s, mark, "PinY") - cell(&s, mark, "LocPinY"));
    assert!((placed.0 - 3.0).abs() < 1e-6 && (placed.1 - 5.0).abs() < 1e-6, "{placed:?}");
    run(&mut s, "shape.move", json!({"ids": [topic], "page": 1, "dx": 1.0, "dy": 0.5}));
    let rode = (cell(&s, mark, "PinX") - cell(&s, mark, "LocPinX"), cell(&s, mark, "PinY") - cell(&s, mark, "LocPinY"));
    assert!((rode.0 - 4.0).abs() < 1e-6 && (rode.1 - 5.5).abs() < 1e-6, "the mark rides with the topic: {rode:?}");
}

/// The formula a shape on page 1 holds of its own in a cell, if any.
fn own_formula(s: &Session, id: u32, name: &str) -> Option<String> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    match &doc.shape(&at)?.sheet.cell(name)?.formula {
        diacraft_doc::FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

#[test]
fn restore_default_color_gives_a_recoloured_note_its_own_colour_back_in_one_step() {
    let mut s = drawing("metric");
    let note = drop_at(&mut s, "sticky-notes.blue", AT);
    let paper = members(&s, note).into_iter().find(|(n, _)| n == "Paper").unwrap().1;
    run(&mut s, "sheet.set_cell", json!({"id": paper, "page": 1, "cell": "FillForegnd", "formula": "RGB(10,20,30)"}));
    assert_eq!(own_formula(&s, paper, "FillForegnd").as_deref(), Some("RGB(10,20,30)"));
    let items = run(&mut s, "shape.actions", json!({"id": note, "page": 1}));
    let row = items["items"].as_array().unwrap().iter().find(|i| i["label"] == "Restore Default Color").unwrap()["row"].as_str().unwrap().to_owned();
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "shape.run_action", json!({"id": note, "page": 1, "row": row}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(own_formula(&s, paper, "FillForegnd"), Some(format!("Sheet.{note}!User.Color")), "the paper reads the note's own colour again");
}

#[test]
fn a_selected_band_of_a_pyramid_moves_its_words_by_its_own_handle() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "pyramid.basic-pyramid", AT);
    let band = members(&s, id).into_iter().find(|(n, _)| n == "Band 1").unwrap().1;
    let before = (cell(&s, band, "TxtPinX"), cell(&s, band, "TxtPinY"));
    run(&mut s, "shape.move_control", json!({"id": band, "page": 1, "row": 0, "dx": 0.25, "dy": 0.1}));
    let after = (cell(&s, band, "TxtPinX"), cell(&s, band, "TxtPinY"));
    assert!((after.0 - before.0 - 0.25).abs() < 1e-6 && (after.1 - before.1 - 0.1).abs() < 1e-6, "{before:?} to {after:?}");
}

/// Each arrow's text block has no side margins, so that a five-letter word fits on one line at the drop size.
#[test]
fn each_arrow_of_circular_arrows_has_no_side_margins() {
    let mut s = drawing("metric");
    let group = drop_at(&mut s, "marketing.circular-arrows", AT);
    let count = held(&s, group, &CellAddr::in_row("User", None, RowKey::name("Count"), "Value"));
    assert_eq!(count, Some(3.0), "a drop holds the default three arrows");
    let arrows: Vec<(String, u32)> = members(&s, group).into_iter().filter(|(name, _)| name.starts_with("Circle ")).collect();
    assert_eq!(arrows.len(), 6, "the master draws six arrows");
    for (name, id) in arrows {
        assert_eq!(cell(&s, id, "LeftMargin"), 0.0, "{name}: the left margin");
        assert_eq!(cell(&s, id, "RightMargin"), 0.0, "{name}: the right margin");
    }
}

/// The arrows of Circular arrows go round the circle at every count the row offers: as many show as the count says, and they start `360 / count` degrees apart.
#[test]
fn circular_arrows_are_spaced_round_the_circle_at_every_count() {
    for count in [3_u32, 4, 5] {
        let mut s = drawing("metric");
        let group = drop_at(&mut s, "marketing.circular-arrows", AT);
        run(&mut s, "shapedata.set", json!({"id": group, "row": "subtype", "value": count.to_string()}));
        // Where each arrow that shows starts: the angle, round the middle of its box, of the first point of each section it draws.
        let mut starts: Vec<f64> = Vec::new();
        // The arrows are the members named for a circle; the other member holds the words and draws nothing.
        for (_, id) in members(&s, group).into_iter().filter(|(name, _)| name.starts_with("Circle ")) {
            let (width, height) = (cell(&s, id, "Width"), cell(&s, id, "Height"));
            let sections = {
                let doc = s.document().unwrap();
                let at = doc.find_shape(Owner::Page(1), id).unwrap();
                Resolver::new(doc).effective_sections(&SheetRef::Shape(at), "Geometry").unwrap_or_default()
            };
            for key in sections {
                let hidden = CellAddr { section: Some(key.clone()), row: None, cell: CellName::new("NoShow") };
                if held(&s, id, &hidden).is_some_and(|v| v != 0.0) {
                    continue;
                }
                let point =
                    |name: &str| held(&s, id, &CellAddr { section: Some(key.clone()), row: Some(RowKey::Ix(1)), cell: CellName::new(name) }).unwrap();
                let (x, y) = (point("X") / width - 0.5, point("Y") / height - 0.5);
                starts.push(y.atan2(x).to_degrees().rem_euclid(360.0));
            }
        }
        starts.sort_by(f64::total_cmp);
        assert_eq!(starts.len(), count as usize, "{count} arrows show: they start at {starts:?}");
        let step = 360.0 / f64::from(count);
        for (k, start) in starts.iter().enumerate() {
            let next = starts.get(k + 1).copied().unwrap_or_else(|| starts[0] + 360.0);
            assert!((next - start - step).abs() < 0.5, "{count} arrows start {step} degrees apart: {starts:?}");
        }
    }
}
