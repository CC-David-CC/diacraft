//! The page background and border designs (`page.designs`, `page.design_background`, `page.design_border`, `page.design_title`; in
//! `docs/editing-commands.md`), through `Session::execute` as the control channel, the CLI and MCP call them. The names, the inks and the proportions are those of DiaCraft's own design boards
//! (`docs/design/decorative-sets/0.2.6/page-decoration-implementation.md`); the pictures are not part of the program.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Shape, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_render::page_paper_size;
use serde_json::json;

use crate::native_common::Dir;
use crate::{bad_params_msg, blank_session, run, snapshot};

const BACKGROUNDS: [&str; 25] = [
    "Brackish Lintel",
    "Inkwell Bank",
    "Shallow Sound",
    "Opposite Shores",
    "Mica Fold",
    "Double Swell",
    "Ripple Reach",
    "Nested Quay",
    "Sounding Grid",
    "Reed Dots",
    "Estuary Wash",
    "Basalt Steps",
    "Tern Cut",
    "Slipway Rise",
    "Folio Seam",
    "Shoal Window",
    "Spindle Rain",
    "Reef Shelf",
    "Salt Ladder",
    "Silt Halo",
    "Jetty Teeth",
    "Firth Fan",
    "Pebble Slope",
    "Tidal Fold",
    "Sketch Paper",
];

const BORDERS: [&str; 24] = [
    "Harbor Docket",
    "Folded Current",
    "Reed Ledger",
    "Beacon Notch",
    "Mooring Plate",
    "Slipcase Rule",
    "Narrows Tab",
    "Sextant Corners",
    "Mudflat Ribbon",
    "Tapered Quill",
    "Pond Gate",
    "Cairn Margin",
    "Ferry Ticket",
    "Sea Glass Rail",
    "Tidal Index",
    "Dockside Seal",
    "Bamboo Bend",
    "Cliff Register",
    "Ink Moor",
    "Loam Saddle",
    "Needle Bay",
    "Harbor Sill",
    "Salt Cartouche",
    "Paper Anchorage",
];

/// The id a design has: its name in lower case with dashes.
fn slug(name: &str) -> String {
    name.to_ascii_lowercase().replace(' ', "-")
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn background_of(s: &Session, page: u32) -> Option<u32> {
    doc(s).page(page).unwrap().back_page
}

/// The shapes of a page, in drawing order: a design's group stands for its members (a design is one group of its pieces).
fn shapes(s: &Session, page: u32) -> Vec<Shape> {
    doc(s)
        .page(page)
        .unwrap()
        .shapes
        .iter()
        .flat_map(
            |shape| {
                if shape.children.is_empty() { vec![shape.as_ref().clone()] } else { shape.children.iter().map(|m| m.as_ref().clone()).collect() }
            },
        )
        .collect()
}

fn resolved(d: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<diacraft_doc::Cell> {
    let at = d.find_shape(Owner::Page(page), id)?;
    Resolver::new(d).resolve(&SheetRef::Shape(at), addr).and_then(|r| r.value.cell.cloned())
}

fn number(s: &Session, page: u32, id: u32, cell: &str) -> f64 {
    resolved(doc(s), page, id, &CellAddr::direct(cell))
        .and_then(|c| c.value.as_ref().and_then(|v| v.number()))
        .unwrap_or_else(|| panic!("shape {id} of page {page} has no number in {cell}"))
}

fn text_of_cell(s: &Session, page: u32, id: u32, cell: &str) -> String {
    resolved(doc(s), page, id, &CellAddr::direct(cell))
        .and_then(|c| c.value.map(|v| v.text().to_lowercase()))
        .unwrap_or_else(|| panic!("shape {id} of page {page} has no value in {cell}"))
}

/// What `User.DiaCraftDecor` of a shape says: its layer and its design (`background:brackish-lintel`).
fn mark(shape: &Shape) -> Option<String> {
    let user = shape.sheet.sections.iter().find(|sec| sec.name.as_str() == "User")?;
    let row = user.rows.iter().find(|row| row.name.as_deref() == Some("DiaCraftDecor"))?;
    row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The ids of the shapes of `page` that carry the mark `layer` (`ground`, `background`, `border` or `title`).
fn layer(s: &Session, page: u32, layer: &str) -> Vec<u32> {
    shapes(s, page).iter().filter(|sh| mark(sh).is_some_and(|m| m.starts_with(&format!("{layer}:")))).map(|sh| sh.id).collect()
}

fn text_of(shape: &Shape) -> String {
    shape
        .text
        .as_ref()
        .map(|t| {
            t.parts
                .iter()
                .filter_map(|p| match p {
                    TextPart::Chars(c) => Some(c.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn title_shape(s: &Session, page: u32) -> Shape {
    let ids = layer(s, page, "title");
    assert_eq!(ids.len(), 1, "one title shape on page {page}: {ids:?}");
    shapes(s, page).into_iter().find(|sh| sh.id == ids[0]).unwrap()
}

/// The shapes of a layer whose fill or line is the ink `ink` (lower case `#rrggbb`).
fn painted(s: &Session, page: u32, which: &str, ink: &str) -> Vec<u32> {
    layer(s, page, which)
        .into_iter()
        .filter(|id| {
            let fill = number(s, page, *id, "FillPattern") != 0.0 && text_of_cell(s, page, *id, "FillForegnd") == ink;
            let line = number(s, page, *id, "LinePattern") != 0.0 && text_of_cell(s, page, *id, "LineColor") == ink;
            fill || line
        })
        .collect()
}

/// A shape's box on its page: the left, the bottom, the width and the height.
fn frame(s: &Session, page: u32, id: u32) -> (f64, f64, f64, f64) {
    let (w, h) = (number(s, page, id, "Width"), number(s, page, id, "Height"));
    (number(s, page, id, "PinX") - number(s, page, id, "LocPinX"), number(s, page, id, "PinY") - number(s, page, id, "LocPinY"), w, h)
}

#[track_caller]
fn near(got: (f64, f64, f64, f64), want: (f64, f64, f64, f64)) {
    for (g, w) in [(got.0, want.0), (got.1, want.1), (got.2, want.2), (got.3, want.3)] {
        assert!((g - w).abs() < 1.0e-6, "box {got:?}, wanted {want:?}");
    }
}

fn apply(s: &mut Session, command: &str, design: &str, page: u32) -> u32 {
    let said = run(s, command, json!({"design": design, "page": page}));
    u32::try_from(said["background_page"].as_u64().unwrap_or_else(|| panic!("{command} {design}: no background_page in {said}"))).unwrap()
}

#[test]
fn the_designs_are_the_24_board_backgrounds_the_sketch_paper_and_the_24_borders_in_board_order() {
    let mut s = Session::isolated();
    let said = run(&mut s, "page.designs", json!({}));
    for (key, names) in [("backgrounds", BACKGROUNDS.as_slice()), ("borders", BORDERS.as_slice())] {
        let list = said[key].as_array().unwrap_or_else(|| panic!("no {key}: {said}"));
        let got: Vec<&str> = list.iter().map(|d| d["name"].as_str().unwrap()).collect();
        assert_eq!(got, names, "{key} in board order");
        for (n, design) in list.iter().enumerate() {
            assert_eq!(design["id"].as_str().unwrap(), slug(names[n]));
            // The Sketch Paper design was drawn from no board.
            if n < 24 {
                let (board, row, column) = (design["board"].as_str().unwrap(), design["row"].as_u64().unwrap(), design["column"].as_u64().unwrap());
                let group = if key == "backgrounds" { "page-backgrounds" } else { "borders-and-titles" };
                let sheet = n / 12 + 1;
                assert_eq!(board, format!("{group}/folio-a-0{sheet}"));
                assert_eq!((row, column), ((n % 12) as u64 / 4 + 1, (n % 12) as u64 % 4 + 1));
            } else {
                assert!(design["board"].is_null() && design["row"].is_null() && design["column"].is_null(), "{design}");
            }
            let inks = design["inks"].as_array().unwrap();
            assert!(inks.iter().all(|i| i.as_str().is_some_and(|t| t.len() == 7 && t.starts_with('#'))), "{inks:?}");
            assert!(inks.iter().any(|i| i == "#EFE9DC"), "paper is an ink of every design: {inks:?}");
        }
    }
}

#[test]
fn every_design_makes_editable_shapes_in_its_own_inks_and_is_one_undo_step() {
    for (command, key, names) in
        [("page.design_background", "backgrounds", BACKGROUNDS.as_slice()), ("page.design_border", "borders", BORDERS.as_slice())]
    {
        let mut s = blank_session();
        let listed = run(&mut s, "page.designs", json!({}));
        for (n, name) in names.iter().enumerate() {
            let id = slug(name);
            let inks: Vec<String> = listed[key][n]["inks"].as_array().unwrap().iter().map(|i| i.as_str().unwrap().to_lowercase()).collect();
            let before = snapshot(&s);
            let back = apply(&mut s, command, &id, 1);
            let after = snapshot(&s);
            assert_eq!(after.undo_steps, before.undo_steps + 1, "{name} is one undo step");
            assert_eq!(background_of(&s, 1), Some(back), "{name}: page 1 names the background page");
            assert!(doc(&s).page(back).unwrap().background, "{name}");
            let made = shapes(&s, back);
            assert!(!made.is_empty(), "{name} makes shapes");
            for shape in &made {
                assert!(mark(shape).is_some(), "{name}: shape {} carries the mark", shape.id);
                assert!(shape.foreign.is_none(), "{name}: shape {} is a picture", shape.id);
                assert!(shape.sheet.sections.iter().any(|sec| sec.name.as_str() == "Geometry"), "{name}: shape {} has geometry", shape.id);
                if number(&s, back, shape.id, "FillPattern") != 0.0 {
                    let ink = text_of_cell(&s, back, shape.id, "FillForegnd");
                    assert!(inks.contains(&ink), "{name}: shape {} is filled in {ink}, not one of {inks:?}", shape.id);
                }
                if number(&s, back, shape.id, "LinePattern") != 0.0 {
                    let ink = text_of_cell(&s, back, shape.id, "LineColor");
                    assert!(inks.contains(&ink), "{name}: shape {} is stroked in {ink}, not one of {inks:?}", shape.id);
                }
                // Every length that follows the page is a formula of the page's size.
                let width = resolved(doc(&s), back, shape.id, &CellAddr::direct("Width")).unwrap();
                assert!(width.formula.text().is_some_and(|f| f.contains("ThePage!")), "{name}: Width of shape {} is fixed", shape.id);
            }
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(snapshot(&s).document, before.document, "{name}: undo takes the whole change back");
            run(&mut s, "edit.redo", json!({}));
            assert_eq!(snapshot(&s).document, after.document, "{name}: redo puts it back");
            run(&mut s, "edit.undo", json!({}));
        }
    }
}

#[test]
fn each_design_looks_different() {
    // A design that draws what another draws would be a mistake in the table: two designs of a family never make the same list of boxes and inks.
    for command in ["page.design_background", "page.design_border"] {
        let names = if command == "page.design_background" { BACKGROUNDS.as_slice() } else { BORDERS.as_slice() };
        let mut seen: Vec<(String, &str)> = Vec::new();
        for name in names {
            let mut s = blank_session();
            let back = apply(&mut s, command, &slug(name), 1);
            let mut look = String::new();
            for shape in shapes(&s, back) {
                let (x, y, w, h) = frame(&s, back, shape.id);
                let rows: usize = shape.sheet.sections.iter().filter(|sec| sec.name.as_str() == "Geometry").map(|sec| sec.rows.len()).sum();
                let fill = if number(&s, back, shape.id, "FillPattern") == 0.0 {
                    "none".to_owned()
                } else {
                    text_of_cell(&s, back, shape.id, "FillForegnd")
                };
                let gradient = resolved(doc(&s), back, shape.id, &CellAddr::direct("FillGradientDir")).and_then(|c| c.value.and_then(|v| v.number()));
                look.push_str(&format!("{x:.3},{y:.3},{w:.3},{h:.3},{rows},{fill},{gradient:?};"));
            }
            if let Some((_, other)) = seen.iter().find(|(l, _)| *l == look) {
                panic!("{name} looks like {other}");
            }
            seen.push((look, name));
        }
    }
}

const TEAL: &str = "#007a8c";
const RUST: &str = "#ae6549";
const INK: &str = "#0b0b0c";
const MIST: &str = "#c3dcd6";
const PAPER: &str = "#efe9dc";

#[test]
fn brackish_lintel_is_a_teal_band_and_a_shorter_rust_rule() {
    // Letter landscape: 11 by 8.5 inches, one logical unit of the 400 by 300 page is 0.0275 inch.
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "brackish-lintel", 1);
    let band = painted(&s, back, "background", TEAL);
    let rule = painted(&s, back, "background", RUST);
    assert_eq!((band.len(), rule.len()), (1, 1));
    // The band is 5 % of the height, at the top.
    near(frame(&s, back, band[0]), (0.0, 8.5 - 0.425, 11.0, 0.425));
    // The rule is 74 % of the width and 2 px wide, 2 % of the height below the band.
    let (x, y, w, h) = frame(&s, back, rule[0]);
    near((x, y, w, h), (0.0, 8.5 - 0.425 - 0.17 - 0.055, 8.14, 0.055));
    assert!((number(&s, back, rule[0], "LineWeight") - 0.055).abs() < 1.0e-9);
    // The paper is the ground.
    let ground = layer(&s, back, "ground");
    assert_eq!(ground.len(), 1);
    assert_eq!(text_of_cell(&s, back, ground[0], "FillForegnd"), PAPER);
    near(frame(&s, back, ground[0]), (0.0, 0.0, 11.0, 8.5));
}

#[test]
fn inkwell_bank_is_a_black_and_a_teal_strip_at_the_left() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "inkwell-bank", 1);
    let black = painted(&s, back, "background", INK);
    let teal = painted(&s, back, "background", TEAL);
    assert_eq!((black.len(), teal.len()), (1, 1));
    near(frame(&s, back, black[0]), (0.0, 0.0, 0.66, 8.5));
    near(frame(&s, back, teal[0]), (0.77, 0.0, 0.66, 8.5));
}

#[test]
fn ripple_reach_is_three_quarter_circles_from_the_lower_left() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "ripple-reach", 1);
    let arcs = painted(&s, back, "background", TEAL);
    assert_eq!(arcs.len(), 3);
    for (n, id) in arcs.iter().enumerate() {
        let r = 11.0 * [0.24, 0.35, 0.46][n];
        near(frame(&s, back, *id), (0.0, 0.0, r, r));
        assert_eq!(number(&s, back, *id, "FillPattern"), 0.0, "an arc is a line");
    }
}

#[test]
fn estuary_wash_is_a_left_to_right_gradient_from_mist_to_paper() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "estuary-wash", 1);
    let ground = layer(&s, back, "ground");
    assert_eq!(ground.len(), 1);
    assert_eq!(number(&s, back, ground[0], "FillGradientEnabled"), 1.0);
    assert_eq!(number(&s, back, ground[0], "FillGradientDir"), 0.0);
    assert_eq!(number(&s, back, ground[0], "FillGradientAngle"), 0.0);
    let stop = |ix: u32| {
        let addr = CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), "GradientStopColor");
        resolved(doc(&s), back, ground[0], &addr).unwrap().value.unwrap().text().to_lowercase()
    };
    assert_eq!((stop(0), stop(1)), (MIST.to_owned(), PAPER.to_owned()));
}

#[test]
fn silt_halo_is_a_radial_gradient_from_the_upper_right() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "silt-halo", 1);
    let ground = layer(&s, back, "ground");
    assert_eq!(number(&s, back, ground[0], "FillGradientDir"), 6.0, "radial from the top right");
}

#[test]
fn harbor_docket_is_a_black_frame_and_a_teal_title_plate_at_the_top_left() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_border", "harbor-docket", 1);
    let u = 0.0275;
    let black = painted(&s, back, "border", INK);
    assert_eq!(black.len(), 1);
    // The perimeter is 6 % of the shorter side (18 px) in from the page, 2 px wide.
    near(frame(&s, back, black[0]), (18.0 * u, 18.0 * u, 11.0 - 36.0 * u, 8.5 - 36.0 * u));
    assert!((number(&s, back, black[0], "LineWeight") - 2.0 * u).abs() < 1.0e-9);
    let plate = painted(&s, back, "border", TEAL);
    assert_eq!(plate.len(), 1);
    let top = 8.5 - 18.0 * u + 9.0 * u;
    near(frame(&s, back, plate[0]), (18.0 * u, top - 26.0 * u, 0.56 * (11.0 - 36.0 * u), 26.0 * u));
    // The title is on the plate, in paper on the teal.
    let title = title_shape(&s, back);
    assert_eq!(text_of(&title), "Title");
    near(frame(&s, back, title.id), frame(&s, back, plate[0]));
    let color = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    assert_eq!(resolved(doc(&s), back, title.id, &color).unwrap().value.unwrap().text().to_lowercase(), PAPER);
}

#[test]
fn a_page_that_changes_size_resizes_its_background_page_and_what_is_drawn_on_it() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "brackish-lintel", 1);
    apply(&mut s, "page.design_border", "harbor-docket", 1);
    let before = snapshot(&s).undo_steps;
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11.0, "page": 1}));
    assert_eq!(snapshot(&s).undo_steps, before + 1, "the size and its background are one step");
    let said = run(&mut s, "page.setup", json!({"page": back}));
    assert_eq!((said["width"].as_f64(), said["height"].as_f64()), (Some(8.5), Some(11.0)), "{said}");
    // u = min(8.5 / 400, 11 / 300) = 0.02125.
    let u = 0.02125;
    let band = painted(&s, back, "background", TEAL);
    near(frame(&s, back, band[0]), (0.0, 11.0 - 0.55, 8.5, 0.55));
    let black = painted(&s, back, "border", INK);
    near(frame(&s, back, black[0]), (18.0 * u, 18.0 * u, 8.5 - 36.0 * u, 11.0 - 36.0 * u));
    assert!((number(&s, back, black[0], "LineWeight") - 2.0 * u).abs() < 1.0e-9);
    run(&mut s, "edit.undo", json!({}));
    let said = run(&mut s, "page.setup", json!({"page": back}));
    assert_eq!(said["width"].as_f64(), Some(11.0));
}

#[test]
fn a_shared_background_page_takes_the_size_of_the_largest_page_that_uses_it() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "inkwell-bank", 1);
    let second = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "page.size", json!({"width": 17.0, "height": 11.0, "page": second}));
    run(&mut s, "page.background", json!({"page": second, "background": back}));
    let said = run(&mut s, "page.setup", json!({"page": back}));
    assert_eq!((said["width"].as_f64(), said["height"].as_f64()), (Some(17.0), Some(11.0)), "{said}");
    // The strips follow it.
    let black = painted(&s, back, "background", INK);
    near(frame(&s, back, black[0]), (0.0, 0.0, 0.06 * 17.0, 11.0));
}

#[test]
fn a_background_and_a_border_share_one_background_page() {
    let mut s = blank_session();
    let first = apply(&mut s, "page.design_background", "shallow-sound", 1);
    let second = apply(&mut s, "page.design_border", "ink-moor", 1);
    assert_eq!(first, second);
    assert_eq!(doc(&s).pages.iter().filter(|p| p.background).count(), 1);
    assert_eq!(layer(&s, first, "ground").len(), 1, "one ground");
    assert!(!layer(&s, first, "background").is_empty() && !layer(&s, first, "border").is_empty());
    // The border is drawn over the background.
    let order: Vec<u32> = shapes(&s, first).iter().map(|sh| sh.id).collect();
    let place = |id: u32| order.iter().position(|o| *o == id).unwrap();
    let last_background = layer(&s, first, "background").into_iter().map(place).max().unwrap();
    let first_border = layer(&s, first, "border").into_iter().map(place).min().unwrap();
    assert!(last_background < first_border, "{order:?}");
}

#[test]
fn the_title_can_be_edited_and_survives_a_change_of_design() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_border", "harbor-docket", 1);
    let before = snapshot(&s).undo_steps;
    let said = run(&mut s, "page.design_title", json!({"text": "Quarterly plan", "page": 1}));
    assert_eq!(said["title"], "Quarterly plan");
    assert_eq!(snapshot(&s).undo_steps, before + 1);
    assert_eq!(text_of(&title_shape(&s, back)), "Quarterly plan");
    // Another border, and a background, keep the words.
    apply(&mut s, "page.design_border", "folded-current", 1);
    assert_eq!(text_of(&title_shape(&s, back)), "Quarterly plan");
    apply(&mut s, "page.design_background", "tern-cut", 1);
    assert_eq!(text_of(&title_shape(&s, back)), "Quarterly plan");
    // The person may also type on the background page as on any page: the next design keeps what they typed.
    let id = title_shape(&s, back).id;
    run(&mut s, "shape.set_text", json!({"id": id, "page": back, "text": "Typed by hand"}));
    apply(&mut s, "page.design_border", "ferry-ticket", 1);
    assert_eq!(text_of(&title_shape(&s, back)), "Typed by hand");
    // The same call again changes nothing and makes no step.
    run(&mut s, "page.design_title", json!({"text": "Typed by hand", "page": 1}));
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "page.design_title", json!({"text": "Typed by hand", "page": 1}));
    assert_eq!(snapshot(&s).undo_steps, steps);
}

#[test]
fn applying_a_design_keeps_the_shapes_a_person_drew_on_the_background_page_and_on_the_page() {
    let mut s = blank_session();
    let drawn = crate::edit::drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let back = apply(&mut s, "page.design_background", "mica-fold", 1);
    let own =
        u32::try_from(run(&mut s, "shape.drop", json!({"master": "ellipse", "page": back, "x": 2.0, "y": 2.0}))["id"].as_u64().unwrap()).unwrap();
    apply(&mut s, "page.design_background", "double-swell", 1);
    apply(&mut s, "page.design_border", "needle-bay", 1);
    run(&mut s, "page.design_border", json!({"design": "none", "page": 1}));
    assert!(shapes(&s, 1).iter().any(|sh| sh.id == drawn), "the page's own shape stays");
    assert!(shapes(&s, back).iter().any(|sh| sh.id == own), "the person's shape on the background page stays");
    // It is drawn over the design.
    let order: Vec<u32> = shapes(&s, back).iter().map(|sh| sh.id).collect();
    assert_eq!(order.last(), Some(&own));
}

#[test]
fn a_person_made_background_page_stays_under_the_design_and_comes_back_without_it() {
    let mut s = blank_session();
    let watermark = u32::try_from(run(&mut s, "page.add", json!({"name": "Watermark", "background": true}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": watermark, "x": 4.0, "y": 4.0}));
    run(&mut s, "page.background", json!({"page": 1, "background": watermark}));
    let before = shapes(&s, watermark);
    let back = apply(&mut s, "page.design_background", "brackish-lintel", 1);
    assert_ne!(back, watermark);
    assert_eq!(background_of(&s, 1), Some(back));
    assert_eq!(background_of(&s, back), Some(watermark), "the person's background is kept under the design");
    assert_eq!(shapes(&s, watermark), before, "and is not changed");
    assert!(layer(&s, back, "ground").is_empty(), "no paper over it");
    // No design: the page has its own background again, and the empty page DiaCraft made goes.
    let said = run(&mut s, "page.design_background", json!({"design": "none", "page": 1}));
    assert_eq!(said["background_page"], watermark);
    assert_eq!(background_of(&s, 1), Some(watermark));
    assert!(doc(&s).page(back).is_none());
    assert_eq!(shapes(&s, watermark), before);
}

#[test]
fn a_design_for_one_page_does_not_change_the_background_another_page_shares() {
    let mut s = blank_session();
    let shared = apply(&mut s, "page.design_background", "inkwell-bank", 1);
    let second = u32::try_from(run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap()).unwrap();
    assert_eq!(background_of(&s, second), Some(shared));
    let before = shapes(&s, shared);
    let own = apply(&mut s, "page.design_background", "salt-ladder", second);
    assert_ne!(own, shared);
    assert_eq!(background_of(&s, 1), Some(shared));
    assert_eq!(background_of(&s, second), Some(own));
    assert_eq!(shapes(&s, shared), before, "the first page's background is as it was");
    // Taking the design off the second page leaves the first one's alone.
    run(&mut s, "page.design_background", json!({"design": "none", "page": second}));
    assert_eq!(background_of(&s, 1), Some(shared));
    assert_eq!(background_of(&s, second), None);
}

#[test]
fn the_calls_that_cannot_be_made_are_refused_in_words_and_change_nothing() {
    let mut s = blank_session();
    let before = snapshot(&s);
    for (command, params, said) in [
        ("page.design_background", json!({"design": "no-such-design"}), "no background design"),
        ("page.design_background", json!({}), "design"),
        ("page.design_border", json!({"design": 7}), "design"),
        ("page.design_border", json!({"design": "harbor-docket", "page": 99}), "no page 99"),
    ] {
        let error = s.execute(command, &params).unwrap_err();
        assert!(bad_params_msg(&error).contains(said), "{command} {params}: {error}");
    }
    let error = s.execute("page.design_title", &json!({"text": "x"})).unwrap_err();
    assert!(error.to_string().contains("no border"), "{error}");
    let after = snapshot(&s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps);
    // Taking away what is not there is no step.
    run(&mut s, "page.design_background", json!({"design": "none"}));
    run(&mut s, "page.design_border", json!({"design": "none"}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
}

/// The design pages of a document: for each, its shapes' marks, boxes, inks and the title's words.
fn picture_of(s: &Session, back: u32) -> Vec<(String, [f64; 4], String, String)> {
    shapes(s, back)
        .iter()
        .map(|sh| {
            let (x, y, w, h) = frame(s, back, sh.id);
            let round = |v: f64| (v * 1.0e6).round() / 1.0e6;
            let fill = if number(s, back, sh.id, "FillPattern") == 0.0 { String::new() } else { text_of_cell(s, back, sh.id, "FillForegnd") };
            (mark(sh).unwrap_or_default(), [round(x), round(y), round(w), round(h)], fill, text_of(sh))
        })
        .collect()
}

#[test]
fn a_design_comes_back_from_a_diacraft_drawing_and_from_a_vsdx_one() {
    for name in ["decor.diacraft", "decor.vsdx"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let back = apply(&mut s, "page.design_background", "estuary-wash", 1);
        apply(&mut s, "page.design_border", "harbor-docket", 1);
        run(&mut s, "page.design_title", json!({"text": "Quarterly plan", "page": 1}));
        let before = picture_of(&s, back);
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path(name) }));
        let first = doc(&again).first_foreground_page().unwrap().id;
        let reopened = background_of(&again, first).unwrap_or_else(|| panic!("{name}: the page names no background"));
        assert!(doc(&again).page(reopened).unwrap().background, "{name}");
        assert_eq!(picture_of(&again, reopened), before, "{name}");
        // The formulas are kept: the design follows a new page size.
        run(&mut again, "page.size", json!({"width": 8.5, "height": 11.0, "page": first}));
        let black = painted(&again, reopened, "border", INK);
        near(frame(&again, reopened, black[0]), (18.0 * 0.02125, 18.0 * 0.02125, 8.5 - 36.0 * 0.02125, 11.0 - 36.0 * 0.02125));
        // The design can be changed in the reopened drawing, and the words stay.
        apply(&mut again, "page.design_border", "pond-gate", first);
        assert_eq!(text_of(&title_shape(&again, reopened)), "Quarterly plan", "{name}");
    }
}

/// A drawing with a design is saved as an `.odg` or `.otg` (`docs/editing-commands.md`): the design stays on its background page, and the file opens with it.
#[test]
fn a_drawing_with_a_design_is_saved_as_an_odg_or_otg_and_opens_with_it() {
    let dir = Dir::new();
    let mut s = blank_session();
    apply(&mut s, "page.design_border", "harbor-docket", 1);
    for name in ["decor.odg", "decor.otg"] {
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path(name) }));
        let doc = again.document().expect("a drawing");
        let page = doc.first_foreground_page().expect("a page");
        let behind = doc.page(page.back_page.expect("the page names the design's page")).expect("it is there");
        assert!(behind.background && !behind.shapes.is_empty(), "{name}: {behind:?}");
    }
}

/// What a gallery tile is drawn from: a page of 4 by 3 inches with the design on it and no title words.
#[test]
fn each_design_has_a_sample_page_a_gallery_tile_is_drawn_from() {
    use diacraft_engine::draw::decor::{self, Family};
    for family in [Family::Background, Family::Border] {
        for design in decor::designs(family) {
            let doc = decor::sample(family, design.id).unwrap_or_else(|e| panic!("{}: {e:?}", design.id));
            let page = doc.first_foreground_page().unwrap();
            let back = doc.page(page.back_page.unwrap()).unwrap();
            assert!(!back.shapes.is_empty(), "{}", design.id);
            assert!(back.shapes.iter().all(|s| s.text.is_none()), "{}: a tile shows no words", design.id);
            let width = diacraft_engine::draw::read_setup(&doc, page.id).unwrap().width;
            assert!((width - decor::SAMPLE_WIDTH).abs() < 1.0e-9, "{}: {width}", design.id);
        }
    }
    assert!(decor::sample(Family::Border, "no-such-design").is_err());
}

/// A title typed for one page does not change the title another page shows from the same design page.
#[test]
fn a_title_for_one_page_does_not_change_the_title_another_page_shares() {
    let mut s = blank_session();
    let shared = apply(&mut s, "page.design_border", "harbor-docket", 1);
    run(&mut s, "page.design_title", json!({"text": "First", "page": 1}));
    let second = u32::try_from(run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap()).unwrap();
    let said = run(&mut s, "page.design_title", json!({"text": "Second", "page": second}));
    let own = u32::try_from(said["background_page"].as_u64().unwrap()).unwrap();
    assert_ne!(own, shared);
    assert_eq!(background_of(&s, second), Some(own));
    assert_eq!(text_of(&title_shape(&s, shared)), "First");
    assert_eq!(text_of(&title_shape(&s, own)), "Second");
    // Setting the words it has makes no copy and no step.
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "page.design_title", json!({"text": "Second", "page": second}));
    assert_eq!(snapshot(&s).undo_steps, steps);
    // One undo takes the copy and the words back together.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(background_of(&s, second), Some(shared));
    assert!(doc(&s).page(own).is_none());
}

/// Choosing the design a page shows again draws it afresh: an edit to its shapes is taken back, the title words stay.
#[test]
fn the_same_design_again_draws_it_afresh_and_keeps_the_title() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_border", "ink-moor", 1);
    run(&mut s, "page.design_title", json!({"text": "Kept", "page": 1}));
    let frame_shape = painted(&s, back, "border", INK)[0];
    run(&mut s, "shape.move", json!({"ids": [frame_shape], "page": back, "dx": 0.5, "dy": 0.5}));
    apply(&mut s, "page.design_border", "ink-moor", 1);
    let u = 0.0275;
    near(frame(&s, back, painted(&s, back, "border", INK)[0]), (18.0 * u, 18.0 * u, 11.0 - 36.0 * u, 8.5 - 36.0 * u));
    assert_eq!(text_of(&title_shape(&s, back)), "Kept");
}

// The named geometry vectors of the written recipes, on a Letter landscape page (11 by 8.5 inches).

#[test]
fn jetty_teeth_are_six_diminishing_narrow_teeth_at_the_upper_right() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "jetty-teeth", 1);
    let teeth = painted(&s, back, "background", TEAL);
    assert_eq!(teeth.len(), 6);
    let boxes: Vec<_> = teeth.iter().map(|id| frame(&s, back, *id)).collect();
    for (n, (x, y, w, h)) in boxes.iter().enumerate() {
        assert!((y + h - 8.5).abs() < 1.0e-6, "tooth {n} hangs from the top: {boxes:?}");
        assert!(*x > 11.0 * 0.6 && x + w <= 11.0 + 1.0e-6, "tooth {n} is at the right: {boxes:?}");
    }
    for pair in boxes.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        assert!(b.0 > a.0 + a.2 && b.2 < a.2 && b.3 < a.3, "each is narrower and shorter, and further right: {boxes:?}");
    }
}

#[test]
fn basalt_steps_are_three_adjacent_steps_of_14_percent_and_12_24_and_36_percent_at_the_lower_right() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "basalt-steps", 1);
    let steps = painted(&s, back, "background", TEAL);
    assert_eq!(steps.len(), 3);
    for (n, id) in steps.iter().enumerate() {
        let (x, w, h) = (11.0 * [0.58, 0.72, 0.86][n], 11.0 * 0.14, 8.5 * [0.12, 0.24, 0.36][n]);
        near(frame(&s, back, *id), (x, 0.0, w, h));
    }
}

#[test]
fn dockside_seal_has_its_disc_in_the_middle_of_the_foot_and_the_nameplate_beside_it() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_border", "dockside-seal", 1);
    let teal = painted(&s, back, "border", TEAL);
    let boxes: Vec<_> = teal.iter().map(|id| frame(&s, back, *id)).collect();
    let disc = boxes.iter().find(|(_, _, w, h)| (w - h).abs() < 1.0e-6 && *w < 1.0).expect("the disc");
    assert!((disc.0 + disc.2 / 2.0 - 5.5).abs() < 1.0e-6, "centred: {disc:?}");
    assert!(disc.1 + disc.3 < 8.5 * 0.25, "at the foot: {disc:?}");
    let plate = boxes.iter().find(|(_, _, w, h)| *w > *h * 3.0 && *w < 8.0).expect("the nameplate");
    assert!(plate.0 > disc.0 + disc.2, "beside the disc: {plate:?} {disc:?}");
    assert!((plate.1 + plate.3 / 2.0 - (disc.1 + disc.3 / 2.0)).abs() < 1.0e-6, "level with it: {plate:?} {disc:?}");
}

/// The two ribbons of Tidal Fold meet at the right edge: no paper shows between them (the teal runs under the rust).
#[test]
fn tidal_fold_has_no_paper_between_its_two_ribbons() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_background", "tidal-fold", 1);
    // The heights, up from the foot of the page, of the corners of a ribbon that lie on the right edge.
    let page_width = page_paper_size(doc(&s), back).unwrap().0;
    let at_the_right = |ink: &str| -> Vec<f64> {
        let id = painted(&s, back, "background", ink)[0];
        let (x, y, _, _) = frame(&s, back, id);
        let d = doc(&s);
        let at = SheetRef::Shape(d.find_shape(Owner::Page(back), id).unwrap());
        Resolver::new(d)
            .effective_rows(&at, &diacraft_doc::SectionKey::new("Geometry", Some(0)))
            .unwrap()
            .iter()
            .filter_map(|row| {
                let cell = |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number());
                let (rx, ry) = (cell("X")?, cell("Y")?);
                ((x + rx - page_width).abs() < 1.0e-6).then_some(y + ry)
            })
            .collect()
    };
    let (teal, rust) = (at_the_right(TEAL), at_the_right(RUST));
    let teal_top = teal.iter().copied().fold(f64::MIN, f64::max);
    let rust_foot = rust.iter().copied().fold(f64::MAX, f64::min);
    assert!(teal_top >= rust_foot, "teal reaches {teal_top}, rust starts at {rust_foot}: {teal:?} {rust:?}");
}

/// The thin teal frame of Mooring Plate is the 2-unit perimeter, as the board shows it.
#[test]
fn mooring_plate_has_the_2_unit_perimeter() {
    let mut s = blank_session();
    let back = apply(&mut s, "page.design_border", "mooring-plate", 1);
    let frames: Vec<u32> = painted(&s, back, "border", TEAL).into_iter().filter(|id| number(&s, back, *id, "LinePattern") != 0.0).collect();
    assert_eq!(frames.len(), 1);
    assert!((number(&s, back, frames[0], "LineWeight") - 2.0 * 0.0275).abs() < 1.0e-9);
}

/// A background page that names a design page counts for the size the design follows (the largest page that names it, directly or through other
/// backgrounds).
#[test]
fn a_design_page_follows_a_larger_background_page_that_names_it() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 4.0, "height": 3.0, "page": 1}));
    let back = apply(&mut s, "page.design_background", "inkwell-bank", 1);
    let big = u32::try_from(run(&mut s, "page.add", json!({"name": "Big", "background": true}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "page.size", json!({"width": 10.0, "height": 8.0, "page": big}));
    run(&mut s, "page.background", json!({"page": big, "background": back}));
    let said = run(&mut s, "page.setup", json!({"page": back}));
    assert_eq!((said["width"].as_f64(), said["height"].as_f64()), (Some(10.0), Some(8.0)), "{said}");
}

/// Over two design pages in one chain: a page names design page 2, which names design page 1. A size the page takes reaches both in the same step, whichever `ID` they have.
#[test]
fn a_design_page_under_another_takes_its_size_from_the_page_at_the_top_of_the_chain_in_one_step() {
    let mut s = blank_session();
    let under = apply(&mut s, "page.design_background", "inkwell-bank", 1);
    let second = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
    let over = apply(&mut s, "page.design_background", "brackish-lintel", second);
    run(&mut s, "page.background", json!({"page": over, "background": under}));
    run(&mut s, "page.background", json!({"page": 1, "background": over}));
    run(&mut s, "page.delete", json!({"id": second}));
    assert!(under < over, "the design page under was made first: {under} and {over}");
    let size = |s: &mut Session, page: u32| {
        let said = run(s, "page.setup", json!({"page": page}));
        (said["width"].as_f64().unwrap(), said["height"].as_f64().unwrap())
    };
    // Growing is followed at once, as the largest page is the page itself.
    run(&mut s, "page.size", json!({"width": 20.0, "height": 20.0, "page": 1}));
    assert_eq!((size(&mut s, over), size(&mut s, under)), ((20.0, 20.0), (20.0, 20.0)));
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "page.size", json!({"width": 5.0, "height": 5.0, "page": 1}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "the size and the design pages are one step");
    assert_eq!((size(&mut s, over), size(&mut s, under)), ((5.0, 5.0), (5.0, 5.0)), "both design pages follow in the same step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((size(&mut s, over), size(&mut s, under)), ((20.0, 20.0), (20.0, 20.0)));
}
