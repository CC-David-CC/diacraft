//! A `Font` of 0 or empty names no face (issue #39): the run is drawn in
//! the application's default face, whatever the root style says.
//!
//! The faces are built in code, so that the test reads the same on every machine: the default one is called `Carlito` and the root style's
//! `Arial`, with the advances of the open faces of those names. The drawing target keeps the face of each run of letters and the height its first
//! letter sits at, which tells the lines apart.

use std::sync::Arc;

use diacraft_doc::{Document, FaceName, Owner, RowKey, ShapeRef};
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::{Paint, Pixmap, Renderer, Target, TextRun, with_face_reader};
use kurbo::{Affine, BezPath, Stroke};

use crate::support::{base, page, rect};

/// The family and the baseline of each run of letters the renderer hands over.
#[derive(Default)]
struct Runs(Vec<(String, f64)>);

impl Target for Runs {
    fn to_px(&self) -> Affine {
        Affine::new([100.0, 0.0, 0.0, -100.0, 0.0, 400.0])
    }
    fn size(&self) -> (f64, f64) {
        (400.0, 400.0)
    }
    fn fill(&mut self, _: &BezPath, _: &Paint, _: bool) {}
    fn fill_with_paint_transform(&mut self, _: &BezPath, _: &Paint, _: bool, _: Affine) {}
    fn stroke(&mut self, _: &BezPath, _: &Stroke, _: &Paint) {}
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }
    fn push_clip(&mut self, _: &BezPath) {}
    fn pop_clip(&mut self) {}
    fn image(&mut self, _: &Arc<Pixmap>, _: Affine) {}
    fn mark(&self) -> usize {
        0
    }
    fn rewind(&mut self, _: usize) {}
    fn wants_text(&self) -> bool {
        true
    }
    fn text_run(&mut self, run: &TextRun<'_>) -> bool {
        let baseline = run.glyphs.first().map_or(0.0, |g| g.y);
        self.0.push((run.face.family().to_owned(), baseline));
        true
    }
}

fn faces() -> FontDb {
    let mut db = FontDb::empty();
    for (family, advance) in [("Carlito", 451), ("Arial", 514)] {
        assert_eq!(db.add_font_data(SynthFont::new(family).styled("Bold").ascii(advance).build()).added, 1, "{family}");
    }
    db
}

/// A box 1.85 inch wide with no margins, showing `Front Panel Module Card` bold at 12 pt in a run whose `Font` is `font`, under a root style that
/// names `Arial` and a font table that lists it alone.
fn card(font: &str) -> Document {
    let shape = rect(1, 1.0, 1.0, 1.85, 0.5)
        .text("Front Panel Module Card")
        .row_cell("Character", None, RowKey::Ix(0), "Font", font)
        .row_cell("Character", None, RowKey::Ix(0), "Style", "1")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.1666666666666667");
    let mut doc = base().root(|r| r.row_cell("Character", None, RowKey::Ix(0), "Font", "Arial")).page(1, page(4.0, 4.0).shape(shape)).build();
    Arc::make_mut(&mut doc.fonts).push(FaceName { name_u: Arc::from("Arial"), raw: Default::default(), ext: Default::default() });
    doc
}

fn drawn(doc: &Document) -> Vec<(String, f64)> {
    let mut target = Runs::default();
    Renderer::with_fonts(faces()).draw_onto(doc, 1, &mut target);
    target.0
}

/// How many baselines the runs sit on.
fn lines(runs: &[(String, f64)]) -> usize {
    let mut at: Vec<f64> = runs.iter().map(|(_, y)| *y).collect();
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    at.len()
}

#[test]
fn a_font_of_0_is_drawn_in_the_default_face_on_one_line_and_not_in_the_root_styles() {
    let at = ShapeRef::top(Owner::Page(1), 0);
    for none in ["0", ""] {
        let doc = card(none);
        assert_eq!(with_face_reader(&doc, |names| names.named_font(&at, 0)), None, "`Font` {none:?} names no face");
        let runs = drawn(&doc);
        assert!(!runs.is_empty(), "the text is drawn");
        assert!(runs.iter().all(|(family, _)| family == "Carlito"), "`Font` {none:?}: {runs:?}");
        assert_eq!(lines(&runs), 1, "`Font` {none:?}: {runs:?}");
    }
    // The root style's face, named on the run, is drawn in it and does not fit the box.
    let doc = card("Arial");
    assert_eq!(with_face_reader(&doc, |names| names.named_font(&at, 0)).as_deref(), Some("Arial"));
    let runs = drawn(&doc);
    assert!(runs.iter().all(|(family, _)| family == "Arial"), "{runs:?}");
    assert_eq!(lines(&runs), 2, "{runs:?}");
}
