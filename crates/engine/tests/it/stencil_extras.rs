//! **real drops** of the Connectors and Callouts stencils (`/`): the 107 masters through `shape.drop`; a link's two ends, its points and its glue; a
//! link that follows the shapes it is glued to; undo; and the three formats. The values of each master's M20 vector are held by the engine's own tests (`stencil/family_extras/tests.rs`).

use std::f64::consts::SQRT_2;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::endfill_roundtrip::{is, px, render};
use crate::odg_build::Dir;
use crate::{blank_session, run, snapshot};

const MM: f64 = 25.4;
const CONNECTORS: usize = 69;
const CALLOUTS: usize = 38;

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn page_id(s: &Session) -> u32 {
    doc(s).pages.iter().find(|p| !p.background).unwrap().id
}

fn id_of(answer: &Json) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn sheet_ref(s: &Session, id: u32) -> SheetRef {
    SheetRef::Shape(doc(s).find_shape(Owner::Page(page_id(s)), id).unwrap_or_else(|| panic!("no shape {id}")))
}

fn read(s: &Session, id: u32, addr: &CellAddr) -> Option<f64> {
    Resolver::new(doc(s)).resolve(&sheet_ref(s, id), addr)?.value.cell?.value.as_ref()?.number()
}

fn cell(s: &Session, id: u32, name: &str) -> f64 {
    read(s, id, &CellAddr::direct(name)).unwrap_or_else(|| panic!("no number in {name} of shape {id}"))
}

fn rows(s: &Session, id: u32, section: &str) -> usize {
    Resolver::new(doc(s)).effective_rows(&sheet_ref(s, id), &SectionKey::new(section, None)).map_or(0, |rows| rows.len())
}

fn ends(s: &Session, id: u32) -> [f64; 4] {
    ["BeginX", "BeginY", "EndX", "EndY"].map(|name| cell(s, id, name))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// What a shape shows as its text: its characters with each field's shown value in its place.
pub(crate) fn shown_text(s: &Session, id: u32) -> String {
    let view = diacraft_engine::draw::shown_text_view(doc(s), page_id(s), id).unwrap_or_else(|| panic!("no shape {id}"));
    let (mut out, mut chars, mut at) = (String::new(), view.chars.chars(), 0);
    for field in &view.fields {
        while at < field.at {
            out.extend(chars.next());
            at += 1;
        }
        out.push_str(&field.text);
    }
    out.extend(chars);
    out
}

/// The ids of a family's masters, from `stencil.open` then `stencil.list`.
fn masters_of(s: &mut Session, stencil: &str) -> Vec<Json> {
    run(s, "stencil.open", json!({ "id": stencil }));
    let listed = run(s, "stencil.list", json!({}));
    let entry = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is not listed"));
    entry["masters"].as_array().unwrap().clone()
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = page_id(s);
    id_of(&run(s, "shape.drop", json!({ "master": master, "page": page, "x": x, "y": y })))
}

#[test]
fn the_two_stencils_are_offered_closed_and_drawing_aids() {
    let mut s = blank_session();
    let listed = run(&mut s, "stencil.list", json!({}));
    for (id, name, count) in [("connectors", "Connectors", CONNECTORS), ("callouts", "Callouts", CALLOUTS)] {
        assert!(listed["stencils"].as_array().unwrap().iter().all(|e| e["id"] != id), "{id} is closed in a new session");
        let entry = listed["available"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is offered"));
        assert_eq!(entry["name"], name);
        assert_eq!(entry["masters_total"], count);
        assert_eq!(entry["category"], "Drawing Aids", "{id}: {entry}");
        assert_eq!(masters_of(&mut blank_session(), id).len(), count);
    }
}

#[test]
fn every_master_drops_centred_on_the_place_with_its_points_and_handles_and_one_undo_takes_it() {
    let mut s = blank_session();
    for (stencil, count) in [("connectors", CONNECTORS), ("callouts", CALLOUTS)] {
        let masters = masters_of(&mut s, stencil);
        assert_eq!(masters.len(), count);
        for m in masters {
            let name = m["id"].as_str().unwrap().to_owned();
            let id = drop_at(&mut s, &name, 4.0, 5.0);
            assert_eq!(rows(&s, id, "Connection"), usize::try_from(m["connection_points"].as_u64().unwrap()).unwrap(), "{name}: points");
            if name == "connectors.star" {
                // Its box is 0 by 0; the listing's size is the span of its handles.
                assert!(near(cell(&s, id, "Width"), 0.0) && near(cell(&s, id, "Height"), 0.0), "{name}");
                assert_eq!(rows(&s, id, "Control"), 8, "{name}");
            } else if m["one_d"] == true {
                let [bx, by, ex, ey] = ends(&s, id);
                assert!(near((bx + ex) / 2.0, 4.0) && near((by + ey) / 2.0, 5.0), "{name}: the link is centred: {:?}", [bx, by, ex, ey]);
                // The blank drawing is a US one, and the Dynamic connector has a US vector of its own (1 by -1 inch); the listing says the metric length.
                let listed = if name == "connectors.dynamic-connector" { 2f64.sqrt() } else { m["width"].as_f64().unwrap() };
                assert!(((ex - bx).hypot(ey - by) - listed).abs() < 2e-4, "{name}: {} long, {listed} listed", (ex - bx).hypot(ey - by));
            } else {
                assert!(near(cell(&s, id, "PinX"), 4.0) && near(cell(&s, id, "PinY"), 5.0), "{name}: the middle is where it was put");
                assert!(near(cell(&s, id, "Width"), m["width"].as_f64().unwrap()), "{name}: width {}", cell(&s, id, "Width"));
                assert!(near(cell(&s, id, "Height"), m["height"].as_f64().unwrap()), "{name}");
            }
            run(&mut s, "edit.undo", json!({}));
            assert!(doc(&s).find_shape(Owner::Page(page_id(&s)), id).is_none(), "{name}: one undo takes the shape");
        }
    }
}

#[test]
fn a_link_of_its_own_vector_keeps_it_on_the_drop_and_its_frame_follows_its_ends() {
    // M5 of each spec: from begin to end, in millimetres. The blank drawing is a US one, where the Dynamic connector spans 1 by -1 inch.
    let vectors: [(&str, (f64, f64)); 4] = [
        ("connectors.dynamic-connector", (25.4, -25.4)),
        ("connectors.universal-connector", (-20.0, -30.0)),
        ("connectors.line-connector", (0.0, -20.0)),
        ("callouts.side-box-callout", (10.0, 15.0)),
    ];
    let mut s = blank_session();
    for (name, (dx, dy)) in vectors {
        let id = drop_at(&mut s, name, 4.0, 5.0);
        let [bx, by, ex, ey] = ends(&s, id);
        assert!((ex - bx - dx / MM).abs() < 1e-3 && (ey - by - dy / MM).abs() < 1e-3, "{name}: {:?}", [ex - bx, ey - by]);
        if name != "connectors.dynamic-connector" {
            // A move of the whole link moves its frame with its ends: the master's formulas are the instance's.
            let (pin_x, pin_y) = (cell(&s, id, "PinX"), cell(&s, id, "PinY"));
            run(&mut s, "shape.move", json!({ "ids": [id], "dx": 1.0, "dy": -0.5 }));
            let [bx2, by2, ex2, ey2] = ends(&s, id);
            assert!(near(bx2, bx + 1.0) && near(by2, by - 0.5) && near(ex2, ex + 1.0) && near(ey2, ey - 0.5), "{name}: the ends moved");
            assert!(near(cell(&s, id, "PinX"), pin_x + 1.0) && near(cell(&s, id, "PinY"), pin_y - 0.5), "{name}: the frame moved");
        }
    }
}

#[test]
fn the_routed_connector_master_routes_and_reroutes_as_the_connector_tools_does() {
    let mut s = blank_session();
    let a = drop_at(&mut s, "rectangle", 2.0, 8.0);
    let b = drop_at(&mut s, "rectangle", 6.0, 4.0);
    let line = drop_at(&mut s, "connectors.dynamic-connector", 4.0, 1.0);
    run(&mut s, "connector.reconnect", json!({ "id": line, "end": "begin", "target": { "id": a } }));
    run(&mut s, "connector.reconnect", json!({ "id": line, "end": "end", "target": { "id": b } }));
    let before = ends(&s, line);
    let path = run(&mut s, "connector.path", json!({ "id": line }));
    run(&mut s, "shape.move", json!({ "ids": [b], "dx": 1.0, "dy": -1.0 }));
    let after = ends(&s, line);
    assert!(!near(after[2], before[2]) || !near(after[3], before[3]), "the end followed the shape");
    assert_ne!(run(&mut s, "connector.path", json!({ "id": line })), path, "and the route was laid again");
}

#[test]
fn a_link_glued_to_a_point_follows_a_move_and_a_resize_and_its_figure_stays_between_its_ends() {
    for name in [
        "connectors.line-connector",
        "connectors.universal-connector",
        "connectors.side-to-side-1",
        "connectors.2-lines",
        "callouts.side-box-callout",
    ] {
        let mut s = blank_session();
        let a = drop_at(&mut s, "rectangle", 3.0, 7.0);
        let line = drop_at(&mut s, name, 6.0, 3.0);
        run(&mut s, "connector.reconnect", json!({ "id": line, "end": "begin", "target": { "id": a, "point": 1 } }));
        let glued = ends(&s, line);
        run(&mut s, "shape.move", json!({ "ids": [a], "dx": 0.5, "dy": 0.25 }));
        let moved = ends(&s, line);
        assert!(near(moved[0], glued[0] + 0.5) && near(moved[1], glued[1] + 0.25), "{name}: the begin followed: {glued:?} {moved:?}");
        assert!(near(moved[2], glued[2]) && near(moved[3], glued[3]), "{name}: the free end stayed");
        run(&mut s, "shape.resize", json!({ "id": a, "x": 2.0, "y": 6.0, "width": 3.0, "height": 2.0 }));
        let resized = ends(&s, line);
        assert!(!near(resized[0], moved[0]) || !near(resized[1], moved[1]), "{name}: the begin followed the resize");
        // The frame reads the ends: its pin is between them.
        let (pin_x, pin_y) = (cell(&s, line, "PinX"), cell(&s, line, "PinY"));
        let (lo_x, hi_x) = (resized[0].min(resized[2]), resized[0].max(resized[2]));
        let (lo_y, hi_y) = (resized[1].min(resized[3]), resized[1].max(resized[3]));
        assert!(pin_x >= lo_x - 1.0 && pin_x <= hi_x + 1.0 && pin_y >= lo_y - 1.0 && pin_y <= hi_y + 1.0, "{name}: {pin_x} {pin_y}");
    }
}

#[test]
fn a_master_with_no_connection_point_is_given_none_and_a_connector_to_it_glues_to_the_whole() {
    let mut s = blank_session();
    let b = drop_at(&mut s, "callouts.blunt-starburst", 3.0, 3.0);
    assert_eq!(rows(&s, b, "Connection"), 0);
    let line = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": b }, "to": { "x": 7.0, "y": 7.0 } })));
    assert_eq!(rows(&s, line, "Connection"), 0);
    assert_eq!(rows(&s, b, "Connection"), 0, "no point was made up");
}

#[test]
fn a_dimension_shows_the_length_it_spans_in_the_units_of_the_drawing() {
    let mut s = blank_session();
    let id = drop_at(&mut s, "callouts.automatic-dimension", 4.0, 5.0);
    let first = shown_text(&s, id);
    assert_eq!(first, "0.79 in.", "the blank drawing is a US one");
    let [bx, _, _, ey] = ends(&s, id);
    run(&mut s, "connector.reconnect", json!({ "id": id, "end": "end", "target": { "x": bx + 2.0, "y": ey } }));
    assert!(near(cell(&s, id, "Width"), 2.0), "the width follows the ends: {}", cell(&s, id, "Width"));
    assert_eq!(shown_text(&s, id), "2 in.");
}

/// What a saved drawing holds of a link or a callout, to compare after a reopen: its ends or its pin and size, its points and its text.
fn state(s: &Session, ids: &[u32]) -> Vec<(Vec<i64>, usize, usize, String)> {
    let round = |v: f64| (v * 1.0e6).round() as i64;
    ids.iter()
        .map(|&id| {
            let geometry = if read(s, id, &CellAddr::direct("BeginX")).is_some() {
                ends(s, id).map(round).to_vec()
            } else {
                ["PinX", "PinY", "Width", "Height"].map(|n| round(cell(s, id, n))).to_vec()
            };
            (geometry, rows(s, id, "Connection"), rows(s, id, "Control"), shown_text(s, id))
        })
        .collect()
}

#[test]
fn links_and_callouts_come_back_from_each_format_and_still_follow() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        let a = drop_at(&mut s, "rectangle", 3.0, 8.0);
        // An `.odg` writes a glued link as a connector with one path of straight lines, so the link glued here for it is the Universal connector (the next test holds what it refuses).
        let glued = if ext == "odg" { "connectors.universal-connector" } else { "connectors.line-connector" };
        let ids: Vec<u32> = [
            (glued, 3.0, 2.0),
            ("connectors.side-to-side-1", 6.0, 2.0),
            ("connectors.bus", 5.0, 6.0),
            ("callouts.side-box-callout", 2.0, 5.0),
            ("callouts.yellow-note", 6.0, 8.0),
            ("callouts.automatic-dimension", 5.0, 4.0),
        ]
        .iter()
        .map(|(name, x, y)| drop_at(&mut s, name, *x, *y))
        .collect();
        run(&mut s, "connector.reconnect", json!({ "id": ids[0], "end": "begin", "target": { "id": a, "point": 0 } }));
        let want = state(&s, &ids);
        let dir = Dir::new();
        let path = dir.path(&format!("drawing.{ext}"));
        let saved = run(&mut s, "file.save_as", json!({ "path": path }));
        // An `.odg` says two things in another program's words: the Yellow note's outline as a rectangle and the dimension's field as its characters. DiaCraft's data holds both.
        let odg_only = ["has an outline that is written as a rectangle", "has no element in an .odg that is read back as a field"];
        let warnings = saved.get("warnings").and_then(Json::as_array).cloned().unwrap_or_default();
        if ext == "odg" {
            assert!(warnings.iter().all(|w| odg_only.iter().any(|said| w.as_str().is_some_and(|w| w.contains(said)))), "{saved}");
        } else {
            assert!(warnings.is_empty(), "{ext}: {saved}");
        }
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        assert_eq!(state(&back, &ids), want, "{ext}");
        let before = ends(&back, ids[0]);
        run(&mut back, "shape.move", json!({ "ids": [a], "dx": 0.5, "dy": 0.0 }));
        assert!(near(ends(&back, ids[0])[0], before[0] + 0.5), "{ext}: the glue lives");
        let mut as_saved = Session::isolated();
        run(&mut as_saved, "file.open", json!({ "path": path }));
        assert_eq!(crate::native_odg::pixels_apart(doc(&s), doc(&as_saved)), 0, "{ext}: the picture");
        // A drawing opened from the file takes a drop of the same master again, and the master is the one the file brought.
        let again = drop_at(&mut back, "connectors.line-connector", 6.0, 6.0);
        assert_eq!(rows(&back, again, "Control"), 1, "{ext}");
    }
}

/// A glued link whose figure has an arc (Line connector's `ArcTo`, flat until its handle bends it) was refused by an `.odg` save ("route is not a path the writer writes"); the writer says arcs
/// now, so it is a connector of the type `line` glued to the rectangle, its figure in DiaCraft's data, which reads back glued with the picture the session has.
#[test]
fn an_odg_save_writes_a_glued_link_with_an_arc_as_a_connector_of_the_type_line() {
    let mut s = blank_session();
    let a = drop_at(&mut s, "rectangle", 3.0, 8.0);
    let line = drop_at(&mut s, "connectors.line-connector", 3.0, 2.0);
    run(&mut s, "connector.reconnect", json!({ "id": line, "end": "begin", "target": { "id": a, "point": 0 } }));
    let dir = Dir::new();
    let path = dir.path("drawing.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let content = crate::odg_build::content_of(&dir.read("drawing.odg"));
    assert!(content.contains("<draw:connector ") && content.contains("draw:type=\"line\"") && content.contains("draw:start-shape="), "{content}");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    assert!(ends(&back, line).iter().zip(ends(&s, line)).all(|(x, y)| near(*x, y)), "the ends read back");
    assert_eq!(crate::native_odg::pixels_apart(doc(&s), doc(&back)), 0, "the picture");
    let before = ends(&back, line);
    run(&mut back, "shape.move", json!({ "ids": [a], "dx": 0.5, "dy": 0.0 }));
    assert!(near(ends(&back, line)[0], before[0] + 0.5), "the glue lives");
}

/// The owner's ruling (and `callouts.md`, S-R9): the one-dimensional Extras masters whose figure has a closed filled body drop with it
/// filled, in the colour their spec observes (M13). Every other one-dimensional master drops with No Fill (`connector_default_fill.rs`).
pub(crate) const FILLED_BODIES: [(&str, &str); 21] = [
    ("connectors.directed-line-2", BLACK),
    ("connectors.control-transfer", WHITE),
    ("connectors.flexi-arrow", WHITE),
    ("connectors.double-arrowhead", BLACK),
    ("connectors.mid-arrow", BLACK),
    ("connectors.mid-arrow-dotted", BLACK),
    ("connectors.arced-arrow", BLACK),
    ("connectors.dot-and-arrow", BLACK),
    ("connectors.dotted-line", BLACK),
    ("connectors.1-d-single", WHITE),
    ("connectors.1-d-double", WHITE),
    ("connectors.1-d-open-end", WHITE),
    ("connectors.elbow-1", WHITE),
    ("connectors.elbow-2", WHITE),
    ("connectors.ethernet", GREY),
    ("callouts.side-box-callout", WHITE),
    ("callouts.mid-box-callout", WHITE),
    ("callouts.side-elbow-box", WHITE),
    ("callouts.mid-elbow-box", WHITE),
    ("callouts.balloon-horizontal", WHITE),
    ("callouts.balloon-vertical", WHITE),
];
const BLACK: &str = "#000000";
const WHITE: &str = "#FFFFFF";
const GREY: &str = "#E6E6E6";

/// The fill colour a shape's `FillForegnd` resolves to.
fn fill_colour(s: &Session, id: u32) -> String {
    let found = Resolver::new(doc(s)).resolve(&sheet_ref(s, id), &CellAddr::direct("FillForegnd"));
    found.and_then(|f| f.value.cell?.value.as_ref().map(|v| v.text().to_owned())).unwrap_or_default()
}

/// The place on the page of the point (`x`, `y`) of the shape's own frame.
fn on_page(s: &Session, id: u32, (x, y): (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (x - cell(s, id, "LocPinX"), y - cell(s, id, "LocPinY"));
    let (sin, cos) = cell(s, id, "Angle").sin_cos();
    (cell(s, id, "PinX") + dx * cos - dy * sin, cell(s, id, "PinY") + dx * sin + dy * cos)
}

#[test]
fn every_link_with_a_closed_body_drops_with_it_filled_in_its_colour() {
    let mut s = blank_session();
    for (n, (name, colour)) in FILLED_BODIES.into_iter().enumerate() {
        let id = drop_at(&mut s, name, 2.0 + (n % 4) as f64 * 1.8, 1.0 + (n / 4) as f64 * 1.6);
        let own = doc(&s).shape(&doc(&s).find_shape(Owner::Page(page_id(&s)), id).unwrap()).unwrap().sheet.cell("FillPattern").is_some();
        assert!(own, "{name}: the fill is the shape's own");
        assert_eq!(cell(&s, id, "FillPattern"), 1.0, "{name}: its body is filled");
        assert!(fill_colour(&s, id).eq_ignore_ascii_case(colour), "{name}: {} is not {colour}", fill_colour(&s, id));
    }
}

/// A point inside a body of a link, in its own frame.
type Inside = fn(&Session, u32) -> (f64, f64);

/// A blank drawing with a blue box over most of the page, and `name` dropped in the middle of it.
fn over_blue(name: &str) -> (Session, u32) {
    let mut s = blank_session();
    let back = drop_at(&mut s, "rectangle", 4.0, 5.0);
    run(&mut s, "shape.resize", json!({ "id": back, "x": 0.5, "y": 0.5, "width": 7.5, "height": 9.0 }));
    run(&mut s, "shape.format", json!({ "ids": [back], "fill": "#3366CC" }));
    let id = drop_at(&mut s, name, 4.0, 5.0);
    // The words a master shows would cover the places looked at.
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "" }));
    (s, id)
}

const BLUE: [u8; 3] = [0x33, 0x66, 0xCC];

fn pixel(s: &Session, id: u32, at: (f64, f64)) -> [u8; 3] {
    let (x, y) = on_page(s, id, at);
    px(&render(s), x, y)
}

/// A number of a `User` row of the shape.
fn user(s: &Session, id: u32, row: &str) -> f64 {
    read(s, id, &CellAddr::in_row("User", None, RowKey::name(row), "Value")).unwrap_or_else(|| panic!("no User.{row}"))
}

#[test]
fn a_filled_body_paints_its_pixels_over_what_lies_behind() {
    let cases: [(&str, [u8; 3], Inside); 9] = [
        ("connectors.1-d-single", [255, 255, 255], |s, id| (cell(s, id, "Width") * 0.3, cell(s, id, "Height") * 0.5)),
        ("connectors.flexi-arrow", [255, 255, 255], |s, id| (cell(s, id, "Width") * 0.5, 1.0 / MM)),
        ("connectors.control-transfer", [255, 255, 255], |s, id| (cell(s, id, "Width") * 0.5 + 5.0 / MM, cell(s, id, "Height") * 0.5 + 0.8 / MM)),
        ("connectors.mid-arrow", [0, 0, 0], |s, id| (cell(s, id, "Width") * 0.5 - 1.5 / MM, 0.8 / MM)),
        ("connectors.dot-and-arrow", [0, 0, 0], |_, _| (0.0, 0.6 / MM)),
        ("connectors.ethernet", [230, 230, 230], |s, id| (cell(s, id, "Width") * 0.2, cell(s, id, "Height") * 0.3)),
        ("callouts.side-box-callout", [255, 255, 255], |s, id| (cell(s, id, "Width") * 0.1, cell(s, id, "Height") * 0.1)),
        ("callouts.balloon-vertical", [255, 255, 255], |s, id| (cell(s, id, "Width") * 0.1, cell(s, id, "Height") * 0.9)),
        // Inside the wedge: part of the way from the middle of its base, on the box's edge, to the tip.
        ("callouts.balloon-vertical", [255, 255, 255], |s, id| {
            let (x, y) = (cell(s, id, "LocPinX"), cell(s, id, "LocPinY"));
            (x + 0.4 * (user(s, id, "TipX") - x), y + 0.4 * (user(s, id, "TipY") - y))
        }),
    ];
    for (name, colour, inside) in cases {
        let (mut s, id) = over_blue(name);
        let at = inside(&s, id);
        assert!(is(pixel(&s, id, at), colour), "{name}: {:?} at {at:?}", pixel(&s, id, at));
        // A person's No Fill lets what lies behind show.
        run(&mut s, "shape.format", json!({ "ids": [id], "fill": "none" }));
        assert!(is(pixel(&s, id, at), BLUE), "{name}: see-through: {:?}", pixel(&s, id, at));
    }
}

#[test]
fn a_directed_lines_head_takes_the_fill_and_its_shaft_stays_a_line() {
    let (mut s, id) = over_blue("connectors.directed-line-2");
    run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#00AA00" }));
    let head = (cell(&s, id, "Width") * 0.5 - 2.0 / MM, 0.6 / MM);
    assert!(is(pixel(&s, id, head), [0, 0xAA, 0]), "the head: {:?}", pixel(&s, id, head));
    let beside = (cell(&s, id, "Width") * 0.2, 0.8 / MM);
    assert!(is(pixel(&s, id, beside), BLUE), "beside the shaft: {:?}", pixel(&s, id, beside));
}

#[test]
fn a_frame_round_an_area_and_a_rule_are_see_through() {
    let cases: [(&str, Inside); 3] = [
        ("callouts.box-callout", |s, id| (user(s, id, "HW") * 0.5, user(s, id, "HH") * 0.5)),
        ("callouts.oval-callout", |s, id| (user(s, id, "HW") * 0.4, user(s, id, "HH") * 0.4)),
        ("callouts.side-line-callout", |s, id| (cell(s, id, "Width") * 0.3, cell(s, id, "Height") * 0.2)),
    ];
    for (name, inside) in cases {
        let (s, id) = over_blue(name);
        assert_eq!(cell(&s, id, "FillPattern"), 0.0, "{name}");
        let at = inside(&s, id);
        assert!(is(pixel(&s, id, at), BLUE), "{name}: {:?} at {at:?}", pixel(&s, id, at));
    }
}

#[test]
fn the_links_with_no_body_drop_with_no_fill_and_the_mid_arrow_keeps_its_line_end() {
    let mut s = blank_session();
    for name in ["connectors.dynamic-connector", "connectors.single-arrowhead", "connectors.hollow-connect-1", "connectors.comm-link-1"] {
        let id = drop_at(&mut s, name, 4.0, 5.0);
        assert_eq!(cell(&s, id, "FillPattern"), 0.0, "{name}");
    }
    let mid = drop_at(&mut s, "connectors.mid-arrow", 4.0, 3.0);
    assert_eq!((cell(&s, mid, "FillPattern"), cell(&s, mid, "EndArrow")), (1.0, 4.0));
}

/// The fill of a shape: its pattern and the two colours.
fn fill_of(s: &Session, id: u32) -> (f64, String, String) {
    let colour = |name: &str| {
        let found = Resolver::new(doc(s)).resolve(&sheet_ref(s, id), &CellAddr::direct(name));
        found.and_then(|f| f.value.cell?.value.as_ref().map(|v| v.text().to_uppercase())).unwrap_or_default()
    };
    (cell(s, id, "FillPattern"), colour("FillForegnd"), colour("FillBkgnd"))
}

#[test]
fn fills_a_person_picks_and_an_opened_drawing_holds_come_back_from_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        let flexi = drop_at(&mut s, "connectors.flexi-arrow", 3.0, 2.0);
        let dynamic = drop_at(&mut s, "connectors.dynamic-connector", 6.0, 2.0);
        let balloon = drop_at(&mut s, "callouts.balloon-horizontal", 3.0, 5.0);
        let boxed = drop_at(&mut s, "callouts.side-box-callout", 6.0, 5.0);
        let kept = drop_at(&mut s, "connectors.1-d-double", 3.0, 8.0);
        run(&mut s, "shape.format", json!({ "ids": [flexi, balloon], "fill": "none" }));
        run(&mut s, "shape.format", json!({ "ids": [dynamic], "fill": "#AA0000" }));
        for (name, formula) in [("FillPattern", "5"), ("FillForegnd", "RGB(200,0,0)"), ("FillBkgnd", "RGB(0,200,0)")] {
            run(&mut s, "sheet.set_cell", json!({ "id": boxed, "cell": name, "formula": formula }));
        }
        let ids = [flexi, dynamic, balloon, boxed, kept];
        let before = ids.map(|id| fill_of(&s, id));
        assert_eq!(before.clone().map(|f| f.0), [0.0, 1.0, 0.0, 5.0, 1.0], "{ext}");
        let dir = Dir::new();
        // Saved, opened, saved again and opened again: an opened drawing keeps what it holds.
        for turn in ["fills", "again"] {
            let path = dir.path(&format!("{turn}.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": path }));
            assert_eq!(ids.map(|id| fill_of(&s, id)), before, "{ext}: {turn}");
        }
    }
}

/// The shown rows of the menu of a shape: not the separators.
fn menu_of(s: &mut Session, id: u32) -> Vec<Json> {
    let listed = run(s, "shape.actions", json!({ "id": id }));
    let items = listed["items"].as_array().unwrap();
    items.iter().filter(|item| item["menu"] != "-").cloned().collect()
}

#[test]
fn every_declared_menu_row_of_the_two_stencils_runs_through_the_command() {
    let mut s = blank_session();
    let (mut shown, mut changed) = (0, 0);
    for stencil in ["connectors", "callouts"] {
        for m in masters_of(&mut s, stencil) {
            let name = m["id"].as_str().unwrap().to_owned();
            let id = drop_at(&mut s, &name, 4.0, 5.0);
            for item in menu_of(&mut s, id) {
                shown += 1;
                let row = item["row"].as_str().unwrap();
                assert_eq!(item["enabled"], true, "{name}: {item}");
                let before = snapshot(&s);
                let answer = run(&mut s, "shape.run_action", json!({ "id": id, "row": row }));
                if let Some(opens) = answer["opens"].as_str() {
                    assert!(["shape_data", "line_ends", "callout_fields"].contains(&opens), "{name}: {answer}");
                    let now = snapshot(&s);
                    assert_eq!((now.document, now.undo_steps), (before.document, before.undo_steps), "{name}: {row} changes nothing");
                    continue;
                }
                if answer["changed"] == true {
                    changed += 1;
                    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "{name}: {row} is one step");
                    if answer["effect"] == "choose" {
                        let after = menu_of(&mut s, id);
                        assert!(after.iter().any(|i| i["row"] == row && i["checked"] == true), "{name}: {row} is ticked: {after:?}");
                    }
                    run(&mut s, "edit.undo", json!({}));
                    assert_eq!(snapshot(&s).document, before.document, "{name}: {row} undone");
                } else {
                    assert_eq!(snapshot(&s).undo_steps, before.undo_steps, "{name}: {row}: no step when nothing changes");
                }
            }
            run(&mut s, "edit.undo", json!({}));
            assert!(doc(&s).find_shape(Owner::Page(page_id(&s)), id).is_none(), "{name}: the drop is undone");
        }
    }
    // The rows the vectors count as shown, and those that change the drawing from the shape as it was dropped.
    assert_eq!(shown, 125);
    assert!(changed > 40, "{changed} rows changed the drawing");
}

#[test]
fn a_fresh_drop_fills_by_the_stock_rule_whatever_the_drawings_copy_of_the_master_holds() {
    for (name, solid) in [("connectors.line-connector", false), ("network.comm-link", false), ("connectors.1-d-single", true)] {
        let mut s = blank_session();
        let first = drop_at(&mut s, name, 3.0, 5.0);
        let shape = |s: &Session, id: u32| Arc::clone(doc(s).shape(&doc(s).find_shape(Owner::Page(page_id(s)), id).unwrap()).unwrap());
        let master = shape(&s, first).master.unwrap();
        let top = doc(&s).master(master).unwrap().shapes.get(0).unwrap().id;
        // A person gives the drawing's copy of the master a patterned fill.
        run(&mut s, "sheet.set_cell", json!({ "master": master, "id": top, "cell": "FillPattern", "formula": "5" }));
        let held = cell(&s, first, "FillPattern");
        let second = drop_at(&mut s, name, 5.0, 5.0);
        assert_eq!(shape(&s, second).master, Some(master), "{name}: the same master");
        assert_eq!(cell(&s, second, "FillPattern"), if solid { 1.0 } else { 0.0 }, "{name}: the fresh drop");
        assert_eq!(cell(&s, first, "FillPattern"), held, "{name}: the shape dropped before is as it was");
        assert_eq!(held, if solid { 1.0 } else { 5.0 }, "{name}: a shape with no fill of its own follows its master");
        let copy = doc(&s).master(master).unwrap().shapes.get(0).unwrap();
        assert_eq!(copy.sheet.cell("FillPattern").and_then(|c| c.value.as_ref()?.number()), Some(5.0), "{name}: the master keeps it");
    }
}

/// A blank drawing at `drawing` drawing inches to a paper inch.
fn scaled(drawing: f64) -> Session {
    let mut s = blank_session();
    if drawing != 1.0 {
        run(&mut s, "page.scale", json!({ "paper": 1.0, "drawing": drawing }));
    }
    s
}

#[test]
fn a_link_dropped_off_the_grid_keeps_every_digit_of_its_vector_at_every_scale() {
    // A drawing scale beyond the range of eight (a twentieth), one within it and 1:1; the factor a drop writes is 0.05 beyond the range and 1 within.
    for (drawing, factor) in [(1.0, 1.0), (4.0, 1.0), (0.05, 0.05)] {
        for (name, (dx, dy)) in [("connectors.line-connector", (0.0, -20.0)), ("callouts.side-box-callout", (10.0, 15.0))] {
            let mut s = scaled(drawing);
            let page = page_id(&s);
            let at = json!({ "master": name, "page": page, "x": 3.123_456_789_123, "y": 4.987_654_321_987, "snap": false });
            let id = id_of(&run(&mut s, "shape.drop", at));
            let [bx, by, ex, ey] = ends(&s, id);
            let want = (dx / MM * factor, dy / MM * factor);
            assert!((ex - bx - want.0).abs() < 1e-12 && (ey - by - want.1).abs() < 1e-12, "{name} at 1:{drawing}: {} {}", ex - bx, ey - by);
        }
    }
    // The ends a program gives a connector are kept as given.
    let mut s = blank_session();
    let (from, to) = ((1.234_567_890_123, 2.345_678_901_234), (5.456_789_012_345, 3.567_890_123_456));
    let made = run(&mut s, "connector.add", json!({ "from": { "x": from.0, "y": from.1 }, "to": { "x": to.0, "y": to.1 } }));
    assert_eq!(ends(&s, id_of(&made)), [from.0, from.1, to.0, to.1]);
}

/// Whether two numbers agree to all but their last few digits (a part in a million million): what a length worked out twice from the same ends gives, and what no rounding to nine places
/// does.
fn same_digits(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

#[test]
fn the_routed_connector_and_the_dimension_follow_the_drawing_scale() {
    for drawing in [1.0, 0.05, 100.0] {
        // The Dynamic connector's route runs between its ends, which are its US vector times the drop's factor apart.
        let mut s = scaled(drawing);
        let id = drop_at(&mut s, "connectors.dynamic-connector", 4.0, 5.0);
        let [bx, by, ex, ey] = ends(&s, id);
        assert!((ex - bx - drawing).abs() < 1e-12 && (ey - by + drawing).abs() < 1e-12, "1:{drawing}: {} {}", ex - bx, ey - by);
        // Its frame is the run of its ends, and holds every digit of it: on paper it is as large at every scale as at 1:1, to the last places (at 1:0.05 a frame written to nine places of a
        // drawing inch was 2.4 billionths of an inch short on paper). Its text block is as long as the line.
        let distance = (ex - bx).hypot(ey - by);
        assert!(same_digits(distance / drawing, SQRT_2), "1:{drawing}: the ends are {distance} apart");
        for (name, want, on_paper) in [
            ("Width", ex - bx, 1.0),
            ("Height", ey - by, -1.0),
            ("LocPinX", (ex - bx) / 2.0, 0.5),
            ("TxtWidth", distance, SQRT_2),
            ("TxtPinX", (ex - bx) / 2.0, 0.5),
            ("TxtLocPinX", distance / 2.0, SQRT_2 / 2.0),
        ] {
            let got = cell(&s, id, name);
            assert!(same_digits(got, want), "1:{drawing}: {name} is {got}, for ends {distance} apart");
            assert!(same_digits(got / drawing, on_paper), "1:{drawing}: {name} is {} on paper", got / drawing);
        }
        let path = run(&mut s, "connector.path", json!({ "id": id }));
        let points = path["points"].as_array().unwrap();
        for (point, (x, y)) in [(points.first(), (bx, by)), (points.last(), (ex, ey))] {
            let point = point.unwrap();
            let paper = (point[0].as_f64().unwrap() * drawing, point[1].as_f64().unwrap() * drawing);
            assert!((paper.0 - x).abs() < 1e-6 * drawing && (paper.1 - y).abs() < 1e-6 * drawing, "1:{drawing}: {point} against {x} {y}");
        }
        // The dimension says the length it measures, in drawing units.
        let mut s = scaled(drawing);
        let id = drop_at(&mut s, "callouts.automatic-dimension", 4.0, 5.0);
        let length = 20.0 / MM * drawing;
        assert!(near(cell(&s, id, "Width"), length), "1:{drawing}: {}", cell(&s, id, "Width"));
        assert_eq!(shown_text(&s, id), format!("{} in.", (length * 100.0).round() / 100.0), "1:{drawing}");
    }
}

/// On the control cells a person edits (DiaCraft draws no handle on the page): a change of the Line-arc connector's control moves
/// its text pin, and the Balloon horizontal's control holds a local change of its `X` in a US and a metric drawing.
#[test]
fn the_measured_controls_of_two_masters_move_what_was_measured() {
    let mut s = blank_session();
    let arc = drop_at(&mut s, "connectors.line-arc-connector", 4.0, 5.0);
    let pin = (cell(&s, arc, "TxtPinX"), cell(&s, arc, "TxtPinY"));
    let bow = |s: &Session, column: &str| read(s, arc, &CellAddr::in_row("Control", None, RowKey::name("Bow"), column)).unwrap();
    let to = (bow(&s, "X") + 0.053, bow(&s, "Y") + 0.035);
    run(&mut s, "sheet.set_cell", json!({ "id": arc, "cell": "Controls.Bow", "formula": format!("{} in", to.0) }));
    run(&mut s, "sheet.set_cell", json!({ "id": arc, "cell": "Controls.Bow.Y", "formula": format!("{} in", to.1) }));
    let moved = (cell(&s, arc, "TxtPinX") - pin.0, cell(&s, arc, "TxtPinY") - pin.1);
    assert!((moved.0 - 0.053).abs() < 1e-6 && (moved.1 - 0.035).abs() < 1e-6, "the label goes with the control: {moved:?}");
    for (metric, step) in [(false, 0.048), (true, 0.056)] {
        let mut s = blank_session();
        if metric {
            run(&mut s, "page.scale", json!({ "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm" }));
        }
        let balloon = drop_at(&mut s, "callouts.balloon-horizontal", 4.0, 5.0);
        let wedge = |s: &Session| read(s, balloon, &CellAddr::in_row("Control", None, RowKey::name("Wedge"), "X")).unwrap();
        let to = wedge(&s) + step;
        run(&mut s, "sheet.set_cell", json!({ "id": balloon, "cell": "Controls.Wedge", "formula": format!("{to} in") }));
        run(&mut s, "shape.move", json!({ "ids": [balloon], "dx": 0.5, "dy": 0.25 }));
        assert!((wedge(&s) - to).abs() < 1e-8, "metric {metric}: the control holds the change: {}", wedge(&s));
    }
}

#[test]
fn the_row_key_of_a_named_handle_reads_the_formula_of_the_figure() {
    let mut s = blank_session();
    let id = drop_at(&mut s, "connectors.universal-connector", 4.0, 5.0);
    let first = read(&s, id, &CellAddr::in_row("Control", None, RowKey::name("First"), "Y")).unwrap();
    assert!(near(first, cell(&s, id, "Height") * 0.5), "{first}");
}
