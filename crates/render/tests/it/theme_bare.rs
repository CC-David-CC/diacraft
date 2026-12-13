//! A `THEMEVAL` call that a shape takes from a style or a master answers
//! under the shape's own scheme and Quick Style cells, whatever the style or the master saved beside it. A cached value there is the answer of the sheet that holds
//! the formula; the shape works its own out.
//!
//! Each theme is the composed one of `diacraft_testkit::theme` with accent 1 `#204060` and accent 2 `#604020`; fill entry 2 is a plain `phClr` and fill entry 3 a
//! gradient of `phClr` at 0 and `phClr` with `shade` 75000 at 1. Line entry 2 is a `phClr` with `shade` 87000.

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef, Value};
use diacraft_render::{CellValue, SkipKind, read_cell};
use diacraft_testkit::build::{MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use diacraft_testkit::theme::{ThemeXml, effect, gradient, scheme_clr, solid};

use crate::support::*;

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

fn theme() -> ThemeXml {
    let mut x = ThemeXml::default();
    x.colours[5] = "604020";
    x.fills[1] = solid(&scheme_clr("phClr", &[]));
    x.fills[2] = gradient(&[(0, scheme_clr("phClr", &[])), (100_000, scheme_clr("phClr", &[("shade", 75000)]))], 0);
    x.effects[1] = effect(Some((50_800, 12_700, 5_400_000, &scheme_clr("phClr", &[]))));
    x
}

/// `THEMEVAL()` as a style or a master saves it: the formula and the value that sheet itself came to.
fn call(formula: &str, cached: &str) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(cached)))
}

fn bare(cached: &str) -> Cell {
    call("THEMEVAL()", cached)
}

fn direct(name: &str) -> CellAddr {
    CellAddr::direct(name)
}

fn stop(section: &str, ix: u32, name: &str) -> CellAddr {
    CellAddr::in_row(section, None, RowKey::Ix(ix), name)
}

/// A page whose sheet selects the theme: 40 in all five scheme cells.
fn themed_page() -> PageBuilder {
    FIVE.iter().fold(page(4.0, 4.0), |p, n| p.cell(n, "40"))
}

/// A shape or style that reads the page's scheme: 65534 in all five.
fn follows_page(sb: ShapeBuilder) -> ShapeBuilder {
    FIVE.iter().fold(sb, |sb, n| sb.cell(n, "65534"))
}

fn quick(sb: ShapeBuilder, cells: &[(&str, &str)]) -> ShapeBuilder {
    cells.iter().fold(sb, |sb, (name, value)| sb.cell(name, value))
}

fn themed_doc(mut doc: Document) -> Document {
    doc.themes.push(theme().part());
    doc
}

fn shape_sheet() -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0))
}

/// The colour the picture reads for a cell, as `#rrggbb`; anything else as it was read.
fn hex(doc: &Document, sheet: &SheetRef, addr: CellAddr) -> String {
    match read_cell(doc, sheet, &addr) {
        CellValue::Color(c) => format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b),
        other => format!("{other:?}"),
    }
}

/// A master of one shape (`ID` 5) that selects the theme itself, so that it answers for itself under the master page's 40.
fn master_of(shape: ShapeBuilder) -> MasterBuilder {
    FIVE.iter().fold(MasterBuilder::new(), |m, n| m.cell(n, "40")).shape(follows_page(shape))
}

/// An instance (`ID` 1) of master 1 at (1, 1).
fn instance() -> ShapeBuilder {
    ShapeBuilder::new(1).master(1).cell("PinX", "1").cell("PinY", "1")
}

#[test]
fn themeval_v21_a_styles_bare_call_answers_with_the_shapes_quick_style_cells() {
    let style = FIVE
        .iter()
        .fold(StyleBuilder::new().name("Themed lines").links(Some(0), Some(0), Some(0)), |s, n| s.cell(n, "65534"))
        .cell("QuickStyleLineColor", "0")
        .cell("QuickStyleLineMatrix", "0")
        .set(direct("LineColor"), bare("#000000"));
    let shape = quick(rect(1, 1.0, 1.0, 2.0, 2.0), &[("QuickStyleLineColor", "2"), ("QuickStyleLineMatrix", "2")]).links(Some(1), Some(1), Some(1));
    let doc = themed_doc(base().style(1, style).page(1, themed_page().shape(shape)).build());
    assert_eq!(hex(&doc, &shape_sheet(), direct("LineColor")), "#1d3c5a", "the shape's own entry, not the style's saved answer");
    assert_eq!(hex(&doc, &SheetRef::Style(1), direct("LineColor")), "#000000", "the style holds its own");
}

/// The drawing: the master shape holds `QuickStyleLineColor` 2 and the instance 3, both with line matrix 2.
fn v22() -> Document {
    let master_shape =
        quick(rect(5, 0.0, 0.0, 2.0, 2.0), &[("QuickStyleLineColor", "2"), ("QuickStyleLineMatrix", "2")]).set(direct("LineColor"), bare("#1d3c5a"));
    let inst = quick(instance(), &[("QuickStyleLineColor", "3"), ("QuickStyleLineMatrix", "2")])
        .cell("LineWeight", "0.1")
        .cell("LinePattern", "1")
        .cell("FillPattern", "0");
    themed_doc(base().master(1, master_of(master_shape)).page(1, themed_page().shape(inst)).build())
}

#[test]
fn themeval_v22_a_masters_bare_call_answers_with_the_instances_quick_style_cells() {
    let doc = v22();
    assert_eq!(hex(&doc, &shape_sheet(), direct("LineColor")), "#5a3c1d", "the instance's accent 2, not the master's saved answer");
    let master = SheetRef::Shape(ShapeRef::top(Owner::Master(1), 0));
    assert_eq!(hex(&doc, &master, direct("LineColor")), "#1d3c5a", "the master shape answers for itself");
}

#[test]
fn a_themed_masters_outline_is_drawn_in_the_instances_theme_colour() {
    let pic = draw(&v22());
    assert!(pic.is(1.0, 2.0, (0x5a, 0x3c, 0x1d), 2), "the left edge: {:?}", pic.at(1.0, 2.0));
    assert_eq!(pic.r.count(SkipKind::ThemeUnanswered), 0, "{:?}", pic.r.skipped);
}

#[test]
fn themeval_v23_a_styles_bare_fill_call_answers_with_the_shapes_fill_entry() {
    let style = FIVE
        .iter()
        .fold(StyleBuilder::new().name("Themed fills").links(Some(0), Some(0), Some(0)), |s, n| s.cell(n, "65534"))
        .cell("QuickStyleFillColor", "0")
        .cell("QuickStyleFillMatrix", "0")
        .set(direct("FillForegnd"), bare("#ffffff"));
    let shape = quick(rect(1, 1.0, 1.0, 2.0, 2.0), &[("QuickStyleFillColor", "2"), ("QuickStyleFillMatrix", "2")]).links(Some(1), Some(1), Some(1));
    let doc = themed_doc(base().style(1, style).page(1, themed_page().shape(shape)).build());
    assert_eq!(hex(&doc, &shape_sheet(), direct("FillForegnd")), "#204060", "not the style's saved white");
}

/// The drawing: a master with two `FillGradient` rows of the bare call, saved with the master's own colours, and an instance on fill entry 3.
fn v24() -> Document {
    let master_shape = quick(rect(5, 0.0, 0.0, 2.0, 2.0), &[("QuickStyleFillColor", "2"), ("QuickStyleFillMatrix", "3")])
        .set(stop("FillGradient", 0, "GradientStopColor"), bare("#ff0000"))
        .set(stop("FillGradient", 1, "GradientStopColor"), bare("#00ff00"))
        .row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopPosition", "0")
        .row_cell("FillGradient", None, RowKey::Ix(1), "GradientStopPosition", "1");
    let inst = quick(instance(), &[("QuickStyleFillColor", "2"), ("QuickStyleFillMatrix", "3")]);
    themed_doc(base().master(1, master_of(master_shape)).page(1, themed_page().shape(inst)).build())
}

#[test]
fn themeval_v24_a_masters_gradient_stops_answer_for_the_instance() {
    let doc = v24();
    let stops = [0, 1].map(|ix| hex(&doc, &shape_sheet(), stop("FillGradient", ix, "GradientStopColor")));
    assert_eq!(stops, ["#204060", "#1b3754"], "the instance's entry, not the master's own stops");
}

#[test]
fn a_line_gradient_stop_of_a_master_answers_for_the_instance() {
    // Line entry 5 is a gradient: the row of `IX` 0 is `LineStop1Color`, the selected colour, accent 2 here.
    let master_shape = rect(5, 0.0, 0.0, 2.0, 2.0).set(stop("LineGradient", 0, "GradientStopColor"), bare("#999999"));
    let inst = quick(instance(), &[("QuickStyleLineColor", "3"), ("QuickStyleLineMatrix", "5")]);
    let doc = themed_doc(base().master(1, master_of(master_shape)).page(1, themed_page().shape(inst)).build());
    assert_eq!(hex(&doc, &shape_sheet(), stop("LineGradient", 0, "GradientStopColor")), "#604020");
}

#[test]
fn a_masters_ground_and_shadow_colours_answer_as_fill_color_2_and_shadow_color() {
    // `FillBkgnd` answers as `FillColor2` (a gradient entry gives the selected colour, a solid `phClr` `#4d4d4d` until the census question on the tint
    // answers), and `ShdwForegnd` as `ShadowColor`, here the effect entry's `phClr` of `QuickStyleShadowColor` 3, accent 2.
    let cells = |matrix: &'static str| {
        let inst = quick(
            instance(),
            &[("QuickStyleFillColor", "2"), ("QuickStyleFillMatrix", matrix), ("QuickStyleShadowColor", "3"), ("QuickStyleEffectsMatrix", "2")],
        );
        let master = master_of(rect(5, 0.0, 0.0, 2.0, 2.0).set(direct("FillBkgnd"), bare("#999999")).set(direct("ShdwForegnd"), bare("#999999")));
        themed_doc(base().master(1, master).page(1, themed_page().shape(inst)).build())
    };
    let gradient_entry = cells("3");
    assert_eq!(hex(&gradient_entry, &shape_sheet(), direct("FillBkgnd")), "#204060");
    assert_eq!(hex(&gradient_entry, &shape_sheet(), direct("ShdwForegnd")), "#604020");
    assert_eq!(hex(&cells("2"), &shape_sheet(), direct("FillBkgnd")), "#4d4d4d");
}

#[test]
fn a_call_with_a_default_and_a_guarded_call_answer_for_the_instance_too() {
    // The master saved its own answers: the default (its page selects no theme) and a line of its own. The instance's entry 2 gives 1 point and accent 1 shaded.
    let master_shape = rect(5, 0.0, 0.0, 2.0, 2.0)
        .set(direct("LineWeight"), call("THEMEVAL(\"LineWeight\",0.5)", "0.5"))
        .set(direct("LineColor"), call("THEMEGUARD(THEMEVAL())", "#000000"));
    let inst = quick(instance(), &[("QuickStyleLineColor", "2"), ("QuickStyleLineMatrix", "2")]);
    let doc = themed_doc(base().master(1, MasterBuilder::new().shape(follows_page(master_shape))).page(1, themed_page().shape(inst)).build());
    assert_eq!(hex(&doc, &shape_sheet(), direct("LineColor")), "#1d3c5a");
    let CellValue::Num(weight) = read_cell(&doc, &shape_sheet(), &direct("LineWeight")) else { panic!("a number") };
    assert!((weight - 1.0 / 72.0).abs() < 1e-9, "1 point, not the master's default of half an inch: {weight}");
}

#[test]
fn an_instances_own_saved_value_stands() {
    // `F="Inh"` with a `V` of the instance's own: the file's answer for this shape, which is drawn as saved.
    let master_shape = rect(5, 0.0, 0.0, 2.0, 2.0).set(direct("LineColor"), bare("#1d3c5a"));
    let inst = quick(instance(), &[("QuickStyleLineColor", "3"), ("QuickStyleLineMatrix", "2")]).inh("LineColor", Some("#abcdef"));
    let doc = themed_doc(base().master(1, master_of(master_shape)).page(1, themed_page().shape(inst)).build());
    assert_eq!(hex(&doc, &shape_sheet(), direct("LineColor")), "#abcdef");
}

#[test]
fn a_shape_that_selects_no_theme_keeps_the_value_the_master_saved() {
    // The page holds no scheme cell, so the master's saved colour is all that says what the cell holds: no theme is
    // asked and nothing is reported.
    let master_shape = rect(5, 0.0, 0.0, 2.0, 2.0).set(direct("LineColor"), bare("#caeaae"));
    let inst = quick(instance(), &[("QuickStyleLineColor", "3"), ("QuickStyleLineMatrix", "2")]);
    let master = MasterBuilder::new().shape(follows_page(master_shape));
    let doc = themed_doc(base().master(1, master).page(1, page(4.0, 4.0).shape(inst)).build());
    assert_eq!(hex(&doc, &shape_sheet(), direct("LineColor")), "#caeaae");
    let pic = draw(&doc);
    assert_eq!((pic.r.count(SkipKind::ThemeUnanswered), pic.r.count(SkipKind::UnsavedUnanswered)), (0, 0), "{:?}", pic.r.skipped);
}

#[test]
fn a_file_whose_theme_cannot_answer_keeps_the_value_the_master_saved() {
    // The scheme cells name 40 and the file holds no theme part: the call has no answer.
    let master_shape = rect(5, 0.0, 0.0, 2.0, 2.0).set(direct("LineColor"), bare("#caeaae"));
    let inst = quick(instance(), &[("QuickStyleLineColor", "3"), ("QuickStyleLineMatrix", "2")]);
    let doc = base().master(1, master_of(master_shape)).page(1, themed_page().shape(inst)).build();
    assert_eq!(hex(&doc, &shape_sheet(), direct("LineColor")), "#caeaae");
}

#[test]
fn themed_markers_in_the_line_ground_and_stop_cells_are_all_answered() {
    // The cells of the book finding held as the marker `Themed`: none is reported as unanswered.
    let marker = || bare("Themed");
    let master_shape = rect(5, 0.0, 0.0, 2.0, 2.0)
        .set(direct("LineColor"), marker())
        .set(direct("FillBkgnd"), marker())
        .set(stop("FillGradient", 0, "GradientStopColor"), marker())
        .set(stop("FillGradient", 1, "GradientStopColor"), marker())
        .row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopPosition", "0")
        .row_cell("FillGradient", None, RowKey::Ix(1), "GradientStopPosition", "1");
    let inst = quick(
        instance(),
        &[("QuickStyleLineColor", "3"), ("QuickStyleLineMatrix", "2"), ("QuickStyleFillColor", "2"), ("QuickStyleFillMatrix", "3")],
    )
    .cell("FillGradientEnabled", "1")
    .cell("FillPattern", "1")
    .cell("LinePattern", "1");
    let doc = themed_doc(base().master(1, master_of(master_shape)).page(1, themed_page().shape(inst)).build());
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::ThemeUnanswered), 0, "{:?}", pic.r.skipped);
}

#[test]
fn a_themed_ground_transparency_is_the_fill_entrys_as_the_foregrounds_is() {
    // The fill matrix picks the entry for `FillForegndTrans` and `FillBkgndTrans`. Entry 2 here is 60 percent opaque.
    let mut x = theme();
    x.fills[1] = solid(&scheme_clr("phClr", &[("alpha", 60_000)]));
    let marker = || bare("Themed");
    let master_shape = rect(5, 0.0, 0.0, 2.0, 2.0).set(direct("FillForegndTrans"), marker()).set(direct("FillBkgndTrans"), marker());
    let inst = quick(instance(), &[("QuickStyleFillColor", "2"), ("QuickStyleFillMatrix", "2")]);
    let mut doc = base().master(1, master_of(master_shape)).page(1, themed_page().shape(inst)).build();
    doc.themes.push(x.part());
    for name in ["FillForegndTrans", "FillBkgndTrans"] {
        let CellValue::Num(share) = read_cell(&doc, &shape_sheet(), &direct(name)) else { panic!("{name}: a number") };
        assert!((share - 0.4).abs() < 1e-9, "{name}: {share}");
    }
}

#[test]
fn a_themed_drawing_of_the_marker_cells_of_a_theme_style_reports_no_unanswered_cell() {
    // Three instances whose fill, line and gradient cells are the marker `Themed`, as a `Theme` style of a file holds them: none is reported.
    let marker = || bare("Themed");
    let mut master_shape = rect(5, 0.0, 0.0, 1.0, 1.0);
    for name in [
        "LineColor",
        "LineWeight",
        "LinePattern",
        "FillPattern",
        "FillForegnd",
        "FillBkgnd",
        "FillForegndTrans",
        "FillBkgndTrans",
        "FillGradientEnabled",
        "FillGradientDir",
        "FillGradientAngle",
        "RotateGradientWithShape",
        "ShdwPattern",
        "ShdwForegnd",
    ] {
        master_shape = master_shape.set(direct(name), marker());
    }
    for ix in 0..2 {
        for name in ["GradientStopColor", "GradientStopColorTrans", "GradientStopPosition"] {
            master_shape = master_shape.set(stop("FillGradient", ix, name), marker());
        }
    }
    let cells = [("QuickStyleFillColor", "2"), ("QuickStyleFillMatrix", "3"), ("QuickStyleLineColor", "3"), ("QuickStyleLineMatrix", "2")];
    let page = (1..=3).fold(themed_page(), |page, id| {
        let inst = quick(ShapeBuilder::new(id).master(1).cell("PinX", &(f64::from(id) - 0.5).to_string()).cell("PinY", "1"), &cells);
        page.shape(inst.cell("QuickStyleEffectsMatrix", "2").cell("QuickStyleShadowColor", "3"))
    });
    let doc = themed_doc(base().master(1, master_of(master_shape)).page(1, page).build());
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::ThemeUnanswered), 0, "{:?}", pic.r.skipped);
}
