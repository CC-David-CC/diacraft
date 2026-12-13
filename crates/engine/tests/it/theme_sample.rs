//! The sample drawing a tile of the Effects and Connectors menus shows (the design of the theme schemes):
//! `theme::scheme_sample`, a drawing of one small page in the page's colours, with the scheme's lists in the one cell of its
//! kind. Made in code; the drawing it comes from is never changed.

use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Value as Calc};
use diacraft_doc::{CellAddr, Document, Owner, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::formatting::{ShapeLook, look_of};
use diacraft_engine::theme::{self, ListKind};
use diacraft_render::{Renderer, View};
use serde_json::json;

use crate::edit::{doc, drop_shape};
use crate::{blank_session, run, snapshot};

const PT: f64 = 1.0 / 72.0;

fn themed() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    (s, id)
}

fn sample(d: &Document, kind: ListKind, id: &str) -> Document {
    theme::scheme_sample(d, 1, kind, theme::find_scheme(id).unwrap()).unwrap_or_else(|e| panic!("{id}: {}", e.message))
}

fn answer(d: &Document, id: u32, name: &str) -> f64 {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    match diacraft_calc::evaluate(d, &CellAddress::new(SheetRef::Shape(at), CellAddr::direct(name)), &mut ctx) {
        Calc::Number(q) => q.stored,
        other => panic!("{name} of shape {id}: {other:?}"),
    }
}

fn page_cell(d: &Document, name: &str) -> f64 {
    d.page(1).unwrap().sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("no page cell {name}"))
}

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got}, expected {want}");
}

fn ids(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|s| s.id).collect()
}

#[test]
fn an_effects_tile_is_one_rectangle_in_the_pages_colours_with_the_schemes_effects() {
    let (s, _) = themed();
    let before = snapshot(&s);
    let d = sample(doc(&s), ListKind::Effects, "barkprint");
    assert_eq!(snapshot(&s), before, "the drawing it came from is not changed");
    assert_eq!(d.validate(), Ok(()));
    assert_eq!((d.pages.len(), ids(&d), d.themes.len()), (1, vec![1], 1));
    near(page_cell(&d, "PageWidth"), 1.0, "width");
    near(page_cell(&d, "PageHeight"), 0.75, "height");
    assert_eq!(theme::selection_of(&d, 1).unwrap().numbers(), [1001, 1001, 1202, 1001, 1001, 0, 0]);
    near(answer(&d, 1, "Width"), 0.6, "rectangle width");
    near(answer(&d, 1, "Height"), 0.4, "rectangle height");
    near(answer(&d, 1, "PinX"), 0.5, "rectangle across");
    near(answer(&d, 1, "PinY"), 0.375, "rectangle up");
    near(answer(&d, 1, "LineWeight"), 2.25 * PT, "print line");
    near(answer(&d, 1, "ShapeShdwOffsetX"), 3.0 * PT * std::f64::consts::FRAC_1_SQRT_2, "print shadow");
}

#[test]
fn a_connectors_tile_is_two_squares_and_a_right_angle_connector_between_them() {
    let (s, _) = themed();
    let before = snapshot(&s);
    let d = sample(doc(&s), ListKind::Connectors, "switchback");
    assert_eq!(snapshot(&s), before);
    assert_eq!(d.validate(), Ok(()));
    assert_eq!((d.pages.len(), ids(&d), d.themes.len()), (1, vec![1, 2, 3], 1));
    assert_eq!(theme::selection_of(&d, 1).unwrap().numbers(), [1001, 1001, 1001, 1209, 1001, 0, 0]);
    for square in [1, 2] {
        near(answer(&d, square, "Width"), 0.18, "square width");
        near(answer(&d, square, "Height"), 0.18, "square height");
    }
    // The first square is at the lower left, the second at the upper right.
    assert!(answer(&d, 1, "PinX") < answer(&d, 2, "PinX") && answer(&d, 1, "PinY") < answer(&d, 2, "PinY"));
    near(answer(&d, 3, "LineWeight"), 4.0 * PT, "weight");
    near(answer(&d, 3, "Rounding"), 12.0 * PT, "rounding");
    near(answer(&d, 3, "EndArrow"), 4.0, "arrow");
    near(answer(&d, 3, "EndArrowSize"), 1.0, "arrow size");
    // A right-angle route with two bends: a move and three legs, each along an axis of the page. The rows are in the connector's own frame, which is
    // turned by its `Angle`.
    let (sin, cos) = answer(&d, 3, "Angle").sin_cos();
    let connector = d.shape(&d.find_shape(Owner::Page(1), 3).unwrap()).unwrap();
    let geometry = connector.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    let places: Vec<(f64, f64)> = geometry
        .rows
        .iter()
        .map(|r| {
            let n = |name: &str| r.cells.get(&diacraft_doc::CellName::new(name)).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
            (n("X"), n("Y"))
        })
        .collect();
    assert_eq!(places.len(), 4, "{places:?}");
    let legs: Vec<(f64, f64)> = places
        .windows(2)
        .map(|pair| {
            let (x, y) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
            (x * cos - y * sin, x * sin + y * cos)
        })
        .collect();
    // Out of the first square's right side, up, and into the second square's left side.
    let level = |(dx, dy): (f64, f64)| dx > 0.1 && dy.abs() < 1.0e-6;
    assert!(level(legs[0]) && level(legs[2]) && legs[1].0.abs() < 1.0e-6 && legs[1].1 > 0.1, "{legs:?}");
}

#[test]
fn a_page_with_no_theme_gets_no_sample() {
    let mut s = blank_session();
    drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let scheme = theme::find_scheme("moonhalo").unwrap();
    for kind in [ListKind::Effects, ListKind::Connectors] {
        let refused = theme::scheme_sample(doc(&s), 1, kind, scheme).unwrap_err();
        assert!(refused.message.contains("no theme"), "{}", refused.message);
    }
    let refused = theme::scheme_sample(doc(&s), 99, ListKind::Effects, scheme).unwrap_err();
    assert!(refused.message.contains("no page"), "{}", refused.message);
}

/// The fill, line, line weight, rounding, arrow size, transparencies and shadow of a shape: what the lists decide of its look.
fn looks(d: &Document, id: u32) -> String {
    let l: ShapeLook = look_of(d, 1, &[id]).unwrap().remove(0);
    format!(
        "{:?} {:?} {:.4} {:.6} {} {:.3} {:.3} {:?} {:?}",
        l.fill, l.line, l.weight, l.rounding, l.end_arrow_size, l.fx.fill_transparency, l.fx.line_transparency, l.fx.gradient, l.fx.shadow
    )
}

#[test]
fn a_tile_shows_what_a_press_on_it_gives() {
    for offered in theme::offered_schemes() {
        // The effects: the sample rectangle looks as the page's rectangle does once the page has taken them.
        let (mut s, id) = themed();
        run(&mut s, "theme.variant", json!({"variant": 1}));
        let tile = sample(doc(&s), ListKind::Effects, offered.id);
        run(&mut s, "theme.effects", json!({"scheme": offered.id}));
        assert_eq!(looks(&tile, 1), looks(doc(&s), id), "{} effects", offered.id);
        // The connectors.
        let (mut s, a) = themed();
        let b = drop_shape(&mut s, "legacy.rectangle", 7.0, 6.0);
        let c = run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap() as u32;
        let tile = sample(doc(&s), ListKind::Connectors, offered.id);
        run(&mut s, "theme.connectors", json!({"scheme": offered.id}));
        assert_eq!(looks(&tile, 3), looks(doc(&s), c), "{} connectors", offered.id);
    }
}

#[test]
fn a_tile_shows_the_pages_colour_set_and_variant() {
    let (mut s, id) = themed();
    run(&mut s, "theme.color_set", json!({"set": "brine_ledger"}));
    run(&mut s, "theme.variant", json!({"colors": 1}));
    let tile = sample(doc(&s), ListKind::Effects, "thistledown");
    let numbers = theme::selection_of(&tile, 1).unwrap();
    assert_eq!((numbers.colours, numbers.variation_colours), (1101, 1), "the set's colours and the variant of them");
    assert_eq!(tile.themes.len(), 1, "one part: the page's theme with the colour set's colours");
    run(&mut s, "theme.effects", json!({"scheme": "thistledown"}));
    assert_eq!(looks(&tile, 1), looks(doc(&s), id));
}

/// A page whose colours are a custom set: the set's colours are in a hidden master that the page's `ColorSchemeIndex` formula names, so a tile that
/// carried the page's numbers alone would show the theme's own colours ("in the page's colours"). A second set is made first,
/// whose part has the same number 65535.
#[test]
fn a_tile_shows_the_pages_custom_colour_set() {
    let colours = |first: &str, second: &str| {
        json!({"accent1": first, "accent2": second, "accent3": "#334455", "accent4": "#445566", "accent5": "#556677", "accent6": "#667788",
            "dark": "#000011", "light": "#FFFFEE", "background": "#F0F0F0"})
    };
    let custom = |s: &mut Session| {
        run(s, "theme.colors_new", json!({"name": "Meadow", "colors": colours("#1A5A1A", "#2B6B2B")}));
        run(s, "theme.colors_new", json!({"name": "Harbour", "colors": colours("#C02020", "#E0A000")}));
    };
    let (mut s, id) = themed();
    custom(&mut s);
    let before = snapshot(&s);
    let tile = sample(doc(&s), ListKind::Effects, "barkprint");
    assert_eq!(snapshot(&s), before, "the drawing it came from is not changed");
    assert_eq!(tile.validate(), Ok(()));
    assert_eq!(theme::selection_of(&tile, 1).unwrap().colours, theme::CUSTOM_SCHEME);
    assert_eq!(theme::set_of_page(&tile, 1).map(|set| set.name).as_deref(), Some("Harbour"));
    run(&mut s, "theme.effects", json!({"scheme": "barkprint"}));
    assert_eq!(looks(&tile, 1), looks(doc(&s), id), "effects");
    let (mut s, a) = themed();
    let b = drop_shape(&mut s, "legacy.rectangle", 7.0, 6.0);
    let c = run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap() as u32;
    custom(&mut s);
    let tile = sample(doc(&s), ListKind::Connectors, "switchback");
    run(&mut s, "theme.connectors", json!({"scheme": "switchback"}));
    assert_eq!(looks(&tile, 3), looks(doc(&s), c), "connectors");
}

#[test]
fn a_tile_is_made_for_a_drawing_that_holds_the_most_parts() {
    let (mut s, _) = themed();
    let tiny = Arc::new(diacraft_doc::Theme { part: "x.xml".into(), bytes: Arc::from(&b"<a:theme xmlns:a=\"x\"/>"[..]), ..Default::default() });
    s.edit("Test setup", |d| {
        while d.themes.len() < diacraft_vsdx::MAX_THEMES {
            d.themes.push(tiny.clone());
        }
        Ok(())
    })
    .unwrap();
    let d = sample(doc(&s), ListKind::Effects, "fenlight");
    assert_eq!(d.themes.len(), 1, "nothing but what the page selects");
}

#[test]
fn every_tile_is_drawn_with_no_themed_cell_unanswered_and_no_two_effect_tiles_match() {
    let (s, _) = themed();
    let mut pictures: Vec<(&str, Vec<u8>)> = Vec::new();
    for offered in theme::offered_schemes() {
        for kind in [ListKind::Effects, ListKind::Connectors] {
            let d = sample(doc(&s), kind, offered.id);
            let view = View::fit_page(&d, 1, 96.0).unwrap();
            let done = Renderer::new().render(&d, 1, &view);
            let noted = format!("{:?}", done.skipped);
            assert!(!noted.contains("ThemeUnanswered"), "{} {kind:?}: {noted}", offered.id);
            assert!(done.rgba_premul.as_chunks::<4>().0.iter().any(|p| *p != [255; 4]), "{} {kind:?}: the tile is blank", offered.id);
            if kind == ListKind::Effects {
                if let Some((other, _)) = pictures.iter().find(|(_, px)| *px == done.rgba_premul) {
                    panic!("the tiles of {other} and {} are the same picture", offered.id);
                }
                pictures.push((offered.id, done.rgba_premul));
            }
        }
    }
}

/// The tile of Fogmeadow's Raised style variant, whose effect entry is 10 pt of soft edges, limits them to one eighth of the rectangle's
/// shorter side (0.05 in, 3.6 pt), so that its shape shows. The Original variant's 2.5 pt are below the limit and stay.
#[test]
fn the_fogmeadow_tile_limits_its_soft_edges_to_an_eighth_of_its_shorter_side() {
    let (mut s, _) = themed();
    run(&mut s, "theme.variant", json!({"styles": 3}));
    let d = sample(doc(&s), ListKind::Effects, "fogmeadow");
    assert_eq!(d.validate(), Ok(()));
    near(answer(&d, 1, "SoftEdgesSize"), 0.05, "the sample's soft edges");
    // The Original variant's 2.5 pt are below the limit: the rectangle keeps the style's answer and no size of its own.
    let (s, _) = themed();
    let d = sample(doc(&s), ListKind::Effects, "fogmeadow");
    near(answer(&d, 1, "SoftEdgesSize"), 31_750.0 / 914_400.0, "the smaller soft edges");
    assert!(d.shape(&d.find_shape(Owner::Page(1), 1).unwrap()).unwrap().sheet.cell("SoftEdgesSize").is_none());
}

/// A scheme with no soft edges gives the sample the base makes: nothing is limited, so the rectangle keeps the `Theme` style's
/// `THEMEVAL()` and holds no size of its own.
#[test]
fn a_scheme_with_no_soft_edges_leaves_the_sample_as_the_base_makes_it() {
    let (s, _) = themed();
    let d = sample(doc(&s), ListKind::Effects, "switchback");
    let rectangle = d.shape(&d.find_shape(Owner::Page(1), 1).unwrap()).unwrap();
    assert!(rectangle.sheet.cell("SoftEdgesSize").is_none(), "the rectangle holds a soft edges size of its own");
    near(answer(&d, 1, "SoftEdgesSize"), 0.0, "soft edges");
}

/// The tile of Fogmeadow's Raised style variant shows its shape: its rectangle holds about as much of the tile as the Original variant's,
/// whose soft edges are below the tile's limit. Their fills, lines and corners are the same; only the effect entry differs.
#[test]
fn the_fogmeadow_tile_shows_its_shape() {
    let ink = |styles: u8| {
        let (mut s, _) = themed();
        run(&mut s, "theme.variant", json!({"styles": styles}));
        let d = sample(doc(&s), ListKind::Effects, "fogmeadow");
        let view = View::fit_page(&d, 1, 96.0).unwrap();
        let done = Renderer::new().render(&d, 1, &view);
        let sum: u64 = done.rgba_premul.as_chunks::<4>().0.iter().map(|p| u64::from(255 - p[0].min(p[1]).min(p[2]))).sum();
        sum as f64 / (f64::from(done.width) * f64::from(done.height))
    };
    let original = ink(0);
    let raised = ink(3);
    assert!(raised >= original * 0.7, "the Raised tile shows {raised:.1} a pixel against the Original tile's {original:.1}");
}

/// A press on the tile still gives a person's shapes the scheme's full soft edges: only the sample is limited.
#[test]
fn a_press_on_the_fogmeadow_tile_gives_the_schemes_full_soft_edges() {
    let (mut s, id) = themed();
    run(&mut s, "theme.variant", json!({"styles": 3}));
    run(&mut s, "theme.effects", json!({"scheme": "fogmeadow"}));
    near(answer(doc(&s), id, "SoftEdgesSize"), 10.0 * PT, "the person's shape");
}
