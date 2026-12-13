//! The shadow of a line with marks at its ends: it stops where the line stops under each mark, and the marks cast one too (the owner's ruling of 2026-12-08; a
//! project rule until the reference app's look is measured). The shadows here are opaque and unblurred unless said, so a pixel a shadow covers reads its grey and
//! nothing else. Pages are 4 by 4 inches at 100 pixels to the inch.

use diacraft_doc::{Document, RowKey};
use diacraft_render::export::export_png;
use diacraft_render::limits::WORK_PER_END_FILL;
use diacraft_render::{END_ROW, Renderer, SkipKind};
use diacraft_testkit::build::ShapeBuilder;

use crate::line_ends::{H, closed_section, diamond, diamond_shape, end_shape, with_ends};
use crate::support::*;

/// The grey every shadow here is.
const SHADOW: (u8, u8, u8) = (128, 128, 128);

/// A horizontal line from `(x, y)`, `length` inches long, `weight` heavy with a round cap, black, with `NoFill` on its geometry as a connector has (and a red solid
/// fill in its cells, which only a hollow mark paints).
fn line(id: u32, x: f64, y: f64, length: f64, weight: f64) -> ShapeBuilder {
    let rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", length), ("Y", 0.0)])];
    geom_flag(geometry_of(shape_at(id, x, y, length, 0.0), rows), "NoFill", "1")
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#FF0000")
        .cell("LineWeight", &weight.to_string())
        .cell("LinePattern", "1")
        .cell("LineCap", "0")
        .cell("LineColor", "#000000")
}

/// The connector: from (0.5, 2.5) to (3, 2.5) with the end `number` at size class 6, where the unit `S` of a mark is 0.25 inch and the weight.
fn connector(weight: f64, number: i64) -> ShapeBuilder {
    line(1, 0.5, 2.5, 2.5, weight).cell("EndArrow", &number.to_string()).cell("EndArrowSize", "6")
}

/// `sb` with an opaque, unblurred grey shadow moved by `(dx, dy)` inches.
fn shadowed(sb: ShapeBuilder, dx: f64, dy: f64) -> ShapeBuilder {
    sb.cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", &dx.to_string())
        .cell("ShapeShdwOffsetY", &dy.to_string())
        .cell("ShdwForegnd", "#808080")
}

/// The shadow of the connectors here: 0.8 inch below, so a line at y 2.5 casts one at 1.7.
fn below(sb: ShapeBuilder) -> ShapeBuilder {
    shadowed(sb, 0.0, -0.8)
}

/// The shape the connector ends on: white with no line, its left side at x = 3.
fn target() -> ShapeBuilder {
    rect(2, 3.0, 0.8, 0.8, 2.4).cell("FillForegnd", "#FFFFFF").cell("LinePattern", "0")
}

fn grey(pic: &Pic, x: f64, y: f64) -> bool {
    pic.is(x, y, SHADOW, 6)
}

#[test]
fn a_connectors_shadow_stops_at_its_arrowhead_and_the_arrowhead_casts_one() {
    // Number 4 on a line 0.2 heavy: S is 0.45, the head 0.9 long and 0.45 either side of the line at its back. The line is drawn short, to x 2.145, with a round cap.
    // The whole path in the shadow would pass the tip into the shape the connector ends on, and cast nothing where the head is wider than the line.
    let pic = draw(&one_page(vec![target(), below(connector(0.2, 4))]));
    assert!(pic.is_white(3.05, 1.7), "no shadow past the tip, inside the shape the line ends on: {:?}", pic.at(3.05, 1.7));
    assert!(pic.is_white(2.97, 1.76), "nor beside the point of the head: {:?}", pic.at(2.97, 1.76));
    for y in [1.98, 1.42] {
        assert!(grey(&pic, 2.3, y), "the head's shadow 0.28 off the line near its back, at y {y}: {:?}", pic.at(2.3, y));
    }
    assert!(grey(&pic, 1.5, 1.7), "the shaft casts its shadow as before");
    assert!(pic.is_dark(2.3, 2.5) && pic.is_dark(2.3, 2.75), "the line and its head are drawn as before");
}

#[test]
fn a_mark_at_the_begin_casts_a_shadow_too_and_the_shadow_stops_under_it() {
    let sb = line(1, 0.5, 2.5, 2.5, 0.2).cell("BeginArrow", "4").cell("BeginArrowSize", "6");
    let pic = draw(&one_page(vec![below(sb)]));
    assert!(pic.is_white(0.45, 1.7), "no shadow before the begin: {:?}", pic.at(0.45, 1.7));
    assert!(grey(&pic, 1.2, 1.98) && grey(&pic, 1.2, 1.42), "the head's shadow: {:?} {:?}", pic.at(1.2, 1.98), pic.at(1.2, 1.42));
    assert!(grey(&pic, 3.05, 1.7), "the end with no mark keeps its round cap in the shadow");
}

#[test]
fn the_png_export_draws_the_same_shadow() {
    let doc = one_page(vec![target(), below(connector(0.2, 4))]);
    let out = export_png(&mut Renderer::new(), &doc, 1, PPI).expect("exports");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(out.bytes.as_slice()));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().expect("a PNG");
    let mut pixels = vec![0u8; reader.output_buffer_size().expect("a size")];
    reader.next_frame(&mut pixels).expect("pixels");
    let at = |x: f64, y_up: f64| {
        let (px, py) = ((x * PPI) as usize, ((4.0 - y_up) * PPI) as usize);
        let i = (py * out.width as usize + px) * 4;
        [pixels[i], pixels[i + 1], pixels[i + 2]]
    };
    assert_eq!(at(3.05, 1.7), [255, 255, 255], "no shadow past the tip");
    assert_eq!(at(2.3, 1.98), [128, 128, 128], "the head casts one");
    assert_eq!(at(1.5, 1.7), [128, 128, 128], "so does the shaft");
}

#[test]
fn the_inside_of_a_hollow_mark_casts_a_shadow_where_the_shape_has_a_fill_and_only_its_outline_where_it_has_none() {
    // Number 14 is a hollow head 3 S long (0.87 inch for a line 0.04 heavy) and S either side, and the shaft stops at its back, x 2.13.
    let filled = draw(&one_page(vec![below(connector(0.04, 14))]));
    assert!(grey(&filled, 2.5, 1.76) && grey(&filled, 2.7, 1.7), "inside, a fill casts: {:?}", filled.at(2.5, 1.76));
    let clear = draw(&one_page(vec![below(connector(0.04, 14).cell("FillPattern", "0"))]));
    assert!(clear.is_white(2.7, 1.7), "no fill: nothing inside, and the shaft does not run through the mark: {:?}", clear.at(2.7, 1.7));
    assert!(clear.is_white(2.5, 1.76), "{:?}", clear.at(2.5, 1.76));
    for pic in [&filled, &clear] {
        assert!(grey(pic, 2.13, 1.9), "the outline at the back of the head casts: {:?}", pic.at(2.13, 1.9));
        assert!(grey(pic, 1.5, 1.7), "and the shaft");
    }
}

/// A line 0.05 heavy ending in DiaCraft's filled diamond, drawn at its own size: 1 inch long and 0.25 either side of the line 0.5 inch behind the tip.
fn diamond_line(shadow: bool) -> Document {
    let sb = line(1, 0.5, 2.5, 2.5, 0.05).formula("EndArrow", "USE(\"Filled Diamond\")", "254").cell("EndArrowSize", "2");
    let sb = if shadow { below(sb) } else { sb };
    with_ends(vec![sb], vec![("Filled Diamond", 2, diamond_shape())])
}

#[test]
fn a_custom_end_casts_a_shadow_of_its_masters_drawing_and_is_built_once() {
    let mut renderer = Renderer::new();
    let pic = draw_with(&mut renderer, &diamond_line(true));
    assert!(grey(&pic, 2.5, 1.9) && grey(&pic, 2.5, 1.5), "the diamond's shadow at its widest: {:?}", pic.at(2.5, 1.9));
    assert!(pic.is_white(2.5, 2.0), "and no wider than the diamond");
    assert_eq!(pic.r.count(SkipKind::CustomLineEnd), 0, "{:?}", pic.r.skipped);
    let with_shadow = renderer.work_done();
    let mut plain = Renderer::new();
    draw_with(&mut plain, &diamond_line(false));
    assert_eq!(with_shadow, plain.work_done(), "the end's master is built and counted once, whether or not the line has a shadow");
}

/// A line ending in one of DiaCraft's decorative ends: an outline 0.05 heavy round the diamond, with nothing inside.
fn decorative_line() -> Document {
    let master = end_shape(H, H, (H, H / 2.0), &[]).cell("FillPattern", "0").cell("LineWeight", "0.05").row_cell(
        "User",
        None,
        RowKey::name(END_ROW),
        "Value",
        "test.outline",
    );
    let master = closed_section(master, 0, &diamond(), false);
    let sb = line(1, 0.5, 2.5, 2.5, 0.05).formula("EndArrow", "USE(\"Outline\")", "254").cell("EndArrowSize", "2");
    with_ends(vec![below(sb)], vec![("Outline", 2, master)])
}

#[test]
fn a_decorative_ends_shapes_cast_the_shadow_of_their_outlines() {
    let pic = draw(&decorative_line());
    assert!(grey(&pic, 2.5, 1.95), "the outline's widest point, 0.25 across: {:?}", pic.at(2.5, 1.95));
    assert!(pic.is_white(2.5, 1.85), "nothing inside it: {:?}", pic.at(2.5, 1.85));
    assert!(pic.is_white(2.5, 1.7), "and the shaft's shadow stops at its back: {:?}", pic.at(2.5, 1.7));
    assert!(grey(&pic, 1.5, 1.7), "behind the end the shaft casts");
}

/// A line 0.04 heavy up from (1, 1) to (1, 3) with a solid head (number 4, class 6: 0.58 long and 0.29 either side) and an oblique shadow: leaning 45 degrees, 0.75 as
/// high, then 0.5 right.
fn oblique(sb: ShapeBuilder) -> ShapeBuilder {
    shadowed(sb, 0.5, 0.0)
        .cell("ShapeShdwType", "2")
        .cell("ShapeShdwObliqueAngle", &std::f64::consts::FRAC_PI_4.to_string())
        .cell("ShapeShdwScaleFactor", "0.75")
}

fn upright() -> ShapeBuilder {
    let rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 0.0), ("Y", 2.0)])];
    geom_flag(geometry_of(shape_at(1, 1.0, 1.0, 0.0, 2.0), rows), "NoFill", "1")
        .cell("LineWeight", "0.04")
        .cell("LineColor", "#000000")
        .cell("EndArrow", "4")
        .cell("EndArrowSize", "6")
}

#[test]
fn an_oblique_shadow_leans_the_arrowhead_with_the_line() {
    // The head, tip (1, 3) and back at y 2.42, shears with the line: its shadow is the triangle (2.561, 2.061), (1.963, 1.753), (2.543, 1.753). The shaft's shadow
    // is the 45 degree line through (1.5, 1), so the first probe is in the head's shadow and well off the line's.
    let pic = draw(&one_page(vec![oblique(upright())]));
    assert!(grey(&pic, 2.45, 1.8), "inside the head's leaned shadow: {:?}", pic.at(2.45, 1.8));
    assert!(pic.is_white(1.5, 2.7), "not where the head would be if it only moved right: {:?}", pic.at(1.5, 2.7));
    assert!(grey(&pic, 2.0, 1.5), "the shaft's leaned shadow");
}

#[test]
fn a_blurred_shadow_of_a_line_with_ends_blurs_the_marks_too() {
    let pic = draw(&one_page(vec![below(connector(0.2, 4)).cell("ShapeShdwBlur", "0.05")]));
    let at = |x: f64, y: f64| i32::from(pic.at(x, y)[0]);
    assert!((100..160).contains(&at(2.3, 1.9)), "the head's shadow, inside its edge: {}", at(2.3, 1.9));
    assert!(at(3.2, 1.7) > 240, "nothing far past the tip: {}", at(3.2, 1.7));
    assert_eq!(pic.r.count(SkipKind::ShadowApproximate), 0, "{:?}", pic.r.skipped);
}

#[test]
fn the_marks_are_in_what_a_blurred_shadow_costs() {
    // A blur of 1.4 inch pads each layer by about 290 pixels. The head of number 4 at class 6 makes the shadow's box 58 pixels high where the line's is 8, so fewer of
    // them fit the frame's pixels, and more are drawn hard-edged, than the same lines with no head. Left out of the cost, the shorter shaft would let more fit.
    let hard = |number: i64| {
        let lines: Vec<_> = (1..=80)
            .map(|i| below(line(i, 0.5, 2.5, 2.5, 0.04).cell("EndArrow", &number.to_string()).cell("EndArrowSize", "6")).cell("ShapeShdwBlur", "1.4"))
            .collect();
        draw_with(&mut untimed(), &one_page(lines)).r.count(SkipKind::ShadowApproximate)
    };
    let (plain, headed) = (hard(0), hard(4));
    assert!(plain > 0, "the budget is reached: {plain}");
    assert!(headed > plain, "{headed} hard-edged with heads, {plain} without");
}

#[test]
fn a_line_with_no_marks_casts_the_shadow_of_its_whole_path() {
    let pic = draw(&one_page(vec![below(line(1, 0.5, 2.5, 2.5, 0.2))]));
    assert!(grey(&pic, 3.05, 1.7) && grey(&pic, 0.45, 1.7), "both round caps are in the shadow");
    assert!(pic.is_white(2.3, 1.98), "no wider than the line");
    // A closed path has no ends, so numbers on it change nothing.
    let boxed = |arrow: &str| {
        let sb = rect(1, 1.0, 2.0, 1.5, 1.0).cell("EndArrow", arrow).cell("EndArrowSize", "6").cell("LineWeight", "0.1");
        draw(&one_page(vec![below(sb)]))
    };
    assert_eq!(boxed("4").r.rgba_premul, boxed("0").r.rgba_premul);
}

#[test]
fn a_line_out_of_view_whose_shadow_is_in_view_casts_the_shadow_of_its_marks() {
    // The line is above the page (y 4.5) and its shadow 1 inch below it, at y 3.5, on the page.
    let sb = line(1, 0.5, 4.5, 2.5, 0.2).cell("EndArrow", "4").cell("EndArrowSize", "6");
    let pic = draw(&one_page(vec![shadowed(sb, 0.0, -1.0)]));
    assert!(grey(&pic, 2.3, 3.78), "the head's shadow: {:?}", pic.at(2.3, 3.78));
    assert!(pic.is_white(3.05, 3.5), "and the shaft's stops under it: {:?}", pic.at(3.05, 3.5));
    assert!(grey(&pic, 1.5, 3.5), "the shaft's shadow");
}

#[test]
fn a_shape_with_a_glow_casts_the_same_shadow_of_its_marks() {
    // An effect makes the line ready before the shadow, so this is the other way through the drawing.
    let sb = below(connector(0.2, 4)).cell("GlowSize", "0.05").cell("GlowColor", "#0000FF").cell("GlowColorTrans", "0");
    let pic = draw(&one_page(vec![target(), sb]));
    assert!(pic.is_white(3.05, 1.7), "{:?}", pic.at(3.05, 1.7));
    assert!(grey(&pic, 2.3, 1.98), "{:?}", pic.at(2.3, 1.98));
}

#[test]
fn the_inside_of_a_hollow_mark_in_a_shadow_is_counted_as_work() {
    let work = |sb: ShapeBuilder| {
        let mut renderer = Renderer::new();
        draw_with(&mut renderer, &one_page(vec![sb]));
        renderer.work_done()
    };
    assert_eq!(work(below(connector(0.04, 21))), work(connector(0.04, 21)) + WORK_PER_END_FILL, "one closed part, one more fill");
    assert_eq!(work(below(connector(0.04, 21).cell("FillPattern", "0"))), work(connector(0.04, 21).cell("FillPattern", "0")), "none is filled");
}

#[test]
fn marks_longer_than_the_line_and_wild_shadow_numbers_draw_or_are_left_out_without_a_fault() {
    // Two heads longer than the line leave no shaft: only the marks cast. The begin's head lies toward +x from (2, 2.5), past the line's end at 2.3.
    let short = line(1, 2.0, 2.5, 0.3, 0.04).cell("BeginArrow", "13").cell("BeginArrowSize", "6").cell("EndArrow", "13").cell("EndArrowSize", "6");
    let pic = draw(&one_page(vec![below(short)]));
    assert_eq!(pic.r.count(SkipKind::ShapeFailed), 0, "{:?}", pic.r.skipped);
    assert!(grey(&pic, 2.6, 1.82), "the begin's head casts past where the line ends: {:?}", pic.at(2.6, 1.82));
    for (name, value) in [("ShapeShdwScaleFactor", "1E30"), ("ShapeShdwOffsetX", "1.#INF"), ("ShapeShdwScaleFactor", "0")] {
        let pic = draw(&one_page(vec![below(connector(0.2, 4)).cell(name, value)]));
        assert_eq!(pic.r.count(SkipKind::ShapeFailed), 0, "{name} {value}: {:?}", pic.r.skipped);
        assert!(pic.is_dark(2.3, 2.5), "{name} {value}: the line is drawn");
    }
}
