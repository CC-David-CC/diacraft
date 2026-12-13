//! A themed compound line under a themed sketch (the case, as the research read it).
//!
//! The case: an instance whose `LineWeight` is the cached 1 pt of the inherited `THEMEVAL("LineWeight",0.24 PT)` its master holds, and whose
//! `CompoundType`, `LinePattern` and sketch cells come from the style chain (master shape to "Normal" to "Theme") as bare `THEMEVAL()` calls, under a
//! theme whose line entries are 1 pt thin-thick lines and whose line styles carry a sketch of 2 pt more weight. The line is drawn as two bands of
//! the weight with the sketch's weight added, 3 pt in all: a thin band of 0.6 pt and a thick one of 1.8 pt, the thick on the right of the path's
//! direction of travel (type 3), wobbled, with any dashes scaled by the 3 pt. Without the sketch the bands are 0.2 and 0.6 pt of the 1 pt.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Value};
use diacraft_render::{Paint, Pixmap, Renderer, SkipKind, Target};
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder, StyleBuilder};
use diacraft_testkit::theme::{ThemeXml, line_style, scheme_clr, solid};
use kurbo::{Affine, BezPath, PathEl, Point, Stroke};

use crate::support::*;

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// The cells the "Theme" style holds as a bare `THEMEVAL()` with the marker beside it.
const THEMED: [&str; 7] =
    ["CompoundType", "LinePattern", "SketchEnabled", "SketchAmount", "SketchLineChange", "SketchFillChange", "SketchLineWeight"];

/// One point, in inches.
const PT: f64 = 1.0 / 72.0;

/// Where the path of the instance's outline begins on paper: its pin less its local pin. The first segment runs from here to the right.
const START: Point = Point::new(1.0, 1.5);

/// A target that keeps each stroke the walk hands it, with its path in paper inches (y up).
struct Strokes {
    to_px: Affine,
    size: (f64, f64),
    strokes: Vec<(BezPath, Stroke)>,
    open: usize,
}

impl Target for Strokes {
    fn to_px(&self) -> Affine {
        self.to_px
    }
    fn size(&self) -> (f64, f64) {
        self.size
    }
    fn fill(&mut self, _: &BezPath, _: &Paint, _: bool) {}
    fn fill_with_paint_transform(&mut self, _: &BezPath, _: &Paint, _: bool, _: Affine) {}
    fn stroke(&mut self, path: &BezPath, stroke: &Stroke, _: &Paint) {
        self.strokes.push((path.clone(), stroke.clone()));
    }
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }
    fn push_clip(&mut self, _: &BezPath) {
        self.open += 1;
    }
    fn pop_clip(&mut self) {
        self.open = self.open.saturating_sub(1);
    }
    fn image(&mut self, _: &Arc<Pixmap>, _: Affine) {}
    fn mark(&self) -> usize {
        self.open
    }
    fn rewind(&mut self, mark: usize) {
        self.open = mark;
    }
}

fn strokes_of(doc: &Document) -> Vec<(BezPath, Stroke)> {
    let (w, h) = diacraft_render::page_paper_size(doc, 1).expect("the page has a size");
    let ppi = 100.0;
    let mut target = Strokes { to_px: Affine::new([ppi, 0.0, 0.0, -ppi, 0.0, h * ppi]), size: (w * ppi, h * ppi), strokes: Vec::new(), open: 0 };
    let mut renderer = Renderer::new();
    renderer.set_paper(None);
    let skipped = renderer.draw_onto(doc, 1, &mut target);
    assert!(!skipped.iter().any(|s| matches!(s.kind, SkipKind::ShapeFailed | SkipKind::Recovered)), "nothing was lost: {skipped:?}");
    target.strokes
}

/// A 1 pt thin-thick entry of the line list, in the shape's colour.
fn thin_thick() -> String {
    format!("<a:ln w=\"12700\" cap=\"flat\" cmpd=\"thinThick\" algn=\"ctr\">{}<a:prstDash val=\"solid\"/></a:ln>", solid(&scheme_clr("phClr", &[])))
}

/// A `vt:lineStyle` of `pattern` with the research's sketch: 20 points, line amplitude 15,000, fill amplitude 25,000, 2 pt (25,400 EMU) more weight.
fn sketched(pattern: u32) -> String {
    format!(
        "<vt:lineStyle><vt:lineEx rndg=\"0\" start=\"0\" startSize=\"2\" end=\"0\" endSize=\"2\" pattern=\"{pattern}\"/>\
         <vt:sketch lnAmp=\"15000\" fillAmp=\"25000\" lnWeight=\"25400\" numPts=\"20\"/></vt:lineStyle>"
    )
}

/// Three thin-thick entries. Position n + 1 of the line styles goes with entry n and with effects matrix n: entry 1 is solid and
/// sketched, entry 2 dashed (pattern 2) and sketched, and position 3 has no sketch, for an effects matrix of 3.
fn theme() -> ThemeXml {
    ThemeXml {
        lines: vec![thin_thick(), thin_thick(), thin_thick()],
        line_styles: vec![line_style(0, 0, 2, 0, 2, 1), sketched(1), sketched(2), line_style(0, 0, 2, 0, 2, 1)],
        ..ThemeXml::default()
    }
}

fn themed() -> Cell {
    Cell::with_formula("THEMEVAL()", Some(Value::from_text("Themed")))
}

/// The case, with the instance's `QuickStyleLineMatrix` and `QuickStyleEffectsMatrix`.
fn doc(line_matrix: &str, effects_matrix: &str) -> Document {
    let theme_style = FIVE.iter().fold(StyleBuilder::new().name("Theme").links(Some(0), Some(0), Some(0)), |s, n| s.cell(n, "65534"));
    let theme_style = THEMED.iter().fold(theme_style, |s, n| s.set(CellAddr::direct(n), themed()));
    let normal = StyleBuilder::new().name("Normal").links(Some(1), Some(1), Some(1));
    let master_shape = rect(5, 0.0, 0.0, 2.0, 1.0).links(Some(2), Some(2), Some(2)).set(
        CellAddr::direct("LineWeight"),
        Cell::with_formula("THEMEVAL(\"LineWeight\",0.24 PT)", Some(Value::from_text("0.003333333333333333"))).with_unit("PT"),
    );
    let instance = ShapeBuilder::new(10)
        .master(1)
        .cell("PinX", "2")
        .cell("PinY", "2")
        .cell("Width", "2")
        .cell("Height", "1")
        .cell("LocPinX", "1")
        .cell("LocPinY", "0.5")
        .cell("QuickStyleLineMatrix", line_matrix)
        .cell("QuickStyleEffectsMatrix", effects_matrix)
        .set(CellAddr::direct("LineWeight"), Cell::inherited(Some(Value::from_text("0.01388888888888889"))).with_unit("PT"));
    let sheet = FIVE.iter().fold(page(4.0, 3.0), |p, n| p.cell(n, "40"));
    let mut doc =
        base().style(1, theme_style).style(2, normal).master(1, MasterBuilder::new().shape(master_shape)).page(1, sheet.shape(instance)).build();
    doc.themes.push(theme().part());
    doc
}

/// The two bands, thin first, each with its width in points.
fn bands(strokes: &[(BezPath, Stroke)]) -> [(&BezPath, &Stroke, f64); 2] {
    assert_eq!(strokes.len(), 2, "a compound line of type 3 is two strokes: {:?}", strokes.iter().map(|(_, s)| s.width / PT).collect::<Vec<_>>());
    let mut two: Vec<(&BezPath, &Stroke, f64)> = strokes.iter().map(|(p, s)| (p, s, s.width / PT)).collect();
    two.sort_by(|a, b| a.2.total_cmp(&b.2));
    [two[0], two[1]]
}

fn curves(path: &BezPath) -> usize {
    path.elements().iter().filter(|e| matches!(e, PathEl::CurveTo(..))).count()
}

fn first_point(path: &BezPath) -> Point {
    match path.elements().first() {
        Some(PathEl::MoveTo(p)) => *p,
        other => panic!("a band begins with a move: {other:?}"),
    }
}

fn near(got: f64, want: f64) -> bool {
    (got - want).abs() < 1.0e-6
}

#[test]
fn a_themed_thin_thick_line_under_the_themes_sketch_is_bands_of_the_weight_and_the_sketchs_weight() {
    let strokes = strokes_of(&doc("1", "1"));
    let [thin, thick] = bands(&strokes);
    // The shares of 1 pt and the sketch's 2 pt: 0.2 of 3 pt and 0.6 of it.
    assert!(near(thin.2, 0.6) && near(thick.2, 1.8), "bands of 0.6 and 1.8 pt, not 0.2 and 0.6: {} and {}", thin.2, thick.2);
    assert!(curves(thin.0) > 0 && curves(thick.0) > 0, "both bands follow the sketch's wobbled path");
    // Type 3 is thin then thick, the thick band on the right of the direction of travel. The first segment runs to the right from
    // `START`, so the thick band begins below it (its outer side) and the thin band above it. A sketch keeps the ends of each segment and the way it
    // leaves them, so the bands begin where an unsketched line's do.
    let (t, k) = (first_point(thin.0), first_point(thick.0));
    assert!(k.y < START.y - 0.1 * PT, "the thick band begins right of the travel, below the path: {k:?}");
    assert!(t.y > START.y + 0.1 * PT, "the thin band begins left of it, above: {t:?}");
}

#[test]
fn the_same_line_with_no_sketch_is_bands_of_the_weight_alone_on_the_true_path() {
    let strokes = strokes_of(&doc("1", "3"));
    let [thin, thick] = bands(&strokes);
    assert!(near(thin.2, 0.2) && near(thick.2, 0.6), "bands of 0.2 and 0.6 pt: {} and {}", thin.2, thick.2);
    assert_eq!(curves(thin.0) + curves(thick.0), 0, "no sketch, no wobble");
    let (t, k) = (first_point(thin.0), first_point(thick.0));
    assert!(k.y < START.y && t.y > START.y, "the thick band right of the travel, the thin left: {k:?} {t:?}");
}

#[test]
fn a_dashed_themed_line_scales_its_dashes_by_the_weight_and_the_sketchs_weight() {
    // The pattern's marks and gaps are in units of the drawn width, 3 pt with the sketch and 1 pt without.
    let with = strokes_of(&doc("2", "2"));
    let without = strokes_of(&doc("2", "3"));
    let (with_sketch, no_sketch) = (bands(&with), bands(&without));
    for (s, p) in with_sketch.iter().zip(no_sketch.iter()) {
        assert!(!p.1.dash_pattern.is_empty(), "pattern 2 is dashed");
        assert_eq!(s.1.dash_pattern.len(), p.1.dash_pattern.len(), "the same pattern");
        for (a, b) in s.1.dash_pattern.iter().zip(p.1.dash_pattern.iter()) {
            assert!((a - 3.0 * b).abs() < 1.0e-9, "each mark and gap three times as long at 3 pt as at 1 pt: {a} against {b}");
        }
    }
}
