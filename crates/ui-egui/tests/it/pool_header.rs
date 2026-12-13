//! A BPMN pool's name, in the strip down its left side, is laid out alike in the window and in an export, and alike on
//! every machine. The window draws the page with the renderer an export uses (`canvas/picture.rs`), so with the same faces the two break the
//! name at the same place (a word wider than the line breaks inside itself). The BPMN
//! Diagram template's theme, Inkstone, names DejaVu Sans, which every build now carries (owner ruling of 2026-12-09): the name is set in
//! it whether or not the machine has the face, so "Customer" in bold 12 pt (0.903 inch) breaks in a pool 0.9 inch high (a line of 0.789
//! inch) and fits in one 1.25 inch high, with the bundled faces as with the machine's.
//!
//! Each test paints the window and exports the page, and reads the ink of the strip in both pictures: how far across the strip the words
//! reach and how many lines stand side by side. Set `POOL_HEADER_SHOTS` to a folder to have both pictures written there.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_fonts::FontDb;
use diacraft_render::Renderer;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::{MakeDrawer, bundled_drawer, system_drawer};
use serde_json::json;

use crate::editing::at;
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, run_command};

/// The pool's name: one word, which a strip of 0.9 inch holds in some faces and not in others.
const NAME: &str = "Customer";

/// A dark pixel is ink: the words and the lines are dark on a white page.
const INK: f32 = 0.5;

/// A column of pixels that is ink over this share of the strip's length is one of the pool's lines (its left edge, the line beside the strip), not words.
const RULE: f64 = 0.95;

/// Room left round the strip, in inches, so that a line of words that stands out of the strip on either side (two lines of 12 pt are thicker than it) is read.
const AROUND: f64 = 0.25;

/// A pool, as `shape.drop` of BPMN's Pool makes it on a new drawing of the BPMN Diagram template, named [`NAME`], its one lane `height` inches high, the
/// name in `font` when one is given. The session, the frame's `ID`, and the frame's box: left, bottom, width, height and the strip's thickness, in inches.
struct Pool {
    session: Session,
    frame: u32,
    left: f64,
    bottom: f64,
    height: f64,
    strip: f64,
}

fn number(session: &mut Session, id: u32, formula: &str) -> f64 {
    let answer = session.execute("sheet.evaluate", &json!({"id": id, "page": 1, "formula": formula})).expect("a formula of the frame");
    answer["value"].as_f64().unwrap_or_else(|| panic!("`{formula}` is a number: {answer}"))
}

fn pool(height: f64, font: Option<&str>) -> Pool {
    let mut session = Session::isolated();
    session.execute("file.new", &json!({"template": "bpmn_diagram", "units": "metric"})).expect("a new BPMN drawing");
    session.execute("page.auto_size", &json!({"on": false})).expect("the page keeps its size");
    let made = session.execute("shape.drop", &json!({"master": "bpmn.pool", "page": 1, "x": 4.4, "y": 6.9})).expect("a pool");
    let frame = made["id"].as_u64().expect("the pool's id") as u32;
    let info = session.execute("swimlane.info", &json!({})).expect("the pool's structure");
    let lane = info["structures"][0]["lanes"][0]["id"].as_u64().expect("the pool's lane") as u32;
    session.execute("shape.set_text", &json!({"id": frame, "text": NAME})).expect("the pool named");
    session.execute("shape.set_text", &json!({"id": lane, "text": ""})).expect("the lane unnamed");
    session.execute("shape.resize", &json!({"id": frame, "x": 0.6, "y": 6.3, "width": 10.5, "height": 1.25})).expect("the pool made long");
    session.execute("shape.resize", &json!({"id": lane, "x": 0.9, "y": 6.55, "width": 10.2, "height": height})).expect("the lane made low");
    if let Some(font) = font {
        session.execute("text.format", &json!({"ids": [frame], "font": font})).expect("the name's face");
    }
    let left = number(&mut session, frame, "PinX-LocPinX");
    let bottom = number(&mut session, frame, "PinY-LocPinY");
    let height = number(&mut session, frame, "Height");
    let strip = number(&mut session, frame, "TxtHeight");
    Pool { session, frame, left, bottom, height, strip }
}

/// What a picture shows of the strip's words: how many lines of ink stand side by side, and how far across the strip the ink reaches, in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ink {
    lines: usize,
    across: f64,
}

/// Reads the ink of the strip in a picture: `dark(x, y)` says whether the pixel is ink, `xs` and `ys` are the pixels across the strip (and [`AROUND`] beyond)
/// and along it (inside the frame's top and bottom lines), and `per_inch` is pixels to an inch. A column that is ink over [`RULE`] of its length is a line of
/// the pool and counts as neither ink nor a gap.
fn ink(dark: impl Fn(usize, usize) -> bool, xs: std::ops::Range<usize>, ys: std::ops::Range<usize>, per_inch: f64) -> Ink {
    let length = ys.len().max(1) as f64;
    let mut lines = 0;
    let (mut first, mut last) = (None, None);
    let mut in_line = false;
    let mut line_has_words = false;
    for x in xs {
        let count = ys.clone().filter(|y| dark(x, *y)).count();
        let rule = count as f64 > RULE * length;
        let words = count > 0 && !rule;
        if words {
            first = first.or(Some(x));
            last = Some(x);
        }
        if count == 0 {
            if in_line && line_has_words {
                lines += 1;
            }
            in_line = false;
            line_has_words = false;
        } else {
            in_line = true;
            line_has_words |= words;
        }
    }
    if in_line && line_has_words {
        lines += 1;
    }
    let across = match (first, last) {
        (Some(a), Some(b)) => (b - a + 1) as f64 / per_inch,
        _ => 0.0,
    };
    Ink { lines, across }
}

fn luminance(p: [f32; 3]) -> f32 {
    0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
}

/// The window of `pool`, its page drawn by `drawer`, zoomed to 200 % about the strip, and what it shows of the strip's words.
fn window_ink(pool: Pool, drawer: MakeDrawer, shot: Option<PathBuf>) -> Ink {
    let (left, bottom, height, strip) = (pool.left, pool.bottom, pool.height, pool.strip);
    let app = DiacraftApp::new(pool.session, None).with_inline_pictures(drawer);
    let textures = Textures::default();
    let builder = egui_kittest::Harness::builder().with_size([1600.0, 1000.0]).with_pixels_per_point(1.0).renderer(textures.clone());
    let mut w: Window = builder.build_eframe(|_| {
        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
    });
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    let middle = at(&w, left + strip / 2.0, bottom + height / 2.0);
    run_command(&mut w, "view.zoom", json!({"percent": 200, "x": middle.x, "y": middle.y}));
    // The picture drawn while the view moved is drawn again within the full limits once the view has stood still.
    w.advance(diacraft_ui_egui::canvas::picture::REST_AFTER);
    w.rest();
    let frame = paint(&w, &textures);
    if let Some(path) = shot {
        save_png(&path, frame.clone());
    }
    let (a, b) = (at(&w, left - AROUND, bottom + 0.04), at(&w, left + strip + AROUND, bottom + height - 0.04));
    let per_inch = f64::from((at(&w, left + 1.0, bottom).x - at(&w, left, bottom).x).abs());
    let (width, rows, pixels) = &frame;
    let xs = (a.x.min(b.x).max(0.0) as usize)..(a.x.max(b.x).max(0.0) as usize).min(*width);
    let ys = (a.y.min(b.y).max(0.0) as usize)..(a.y.max(b.y).max(0.0) as usize).min(*rows);
    assert!(xs.len() > 20 && ys.len() > 20, "the strip is on the screen: {xs:?} by {ys:?}");
    ink(|x, y| pixels.get(y * width + x).is_some_and(|p| luminance([p[0], p[1], p[2]]) < INK), xs, ys, per_inch)
}

/// The export of `pool`'s page to a picture at 150 dots an inch, in the faces the engine measures in, and what it shows of the strip's words.
fn export_ink(pool: &mut Pool, dir: &Path, name: &str) -> Ink {
    const DPI: f64 = 150.0;
    let path = dir.join(name);
    pool.session.execute("file.export", &json!({"path": path.to_string_lossy(), "dpi": DPI})).expect("the page exported");
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).expect("the picture")));
    let mut reader = decoder.read_info().expect("a PNG");
    let mut data = vec![0; reader.output_buffer_size().expect("a size")];
    let info = reader.next_frame(&mut data).expect("its pixels");
    let channels = info.color_type.samples();
    let (width, rows) = (info.width as usize, info.height as usize);
    let page_height = rows as f64 / DPI;
    let px = |x: f64| (x * DPI).round().max(0.0) as usize;
    let xs = px(pool.left - AROUND)..px(pool.left + pool.strip + AROUND).min(width);
    let ys = px(page_height - (pool.bottom + pool.height - 0.04))..px(page_height - (pool.bottom + 0.04)).min(rows);
    let dark = |x: usize, y: usize| {
        let i = (y * width + x) * channels;
        data.get(i..i + 3).is_some_and(|p| luminance([p[0], p[1], p[2]].map(|c| f32::from(c) / 255.0)) < INK)
    };
    ink(dark, xs, ys, DPI)
}

/// The lines the renderer lays the pool's name out in with `fonts`, each with its width in inches.
fn laid_lines(pool: &Pool, fonts: &Arc<FontDb>) -> Vec<(String, f64)> {
    let doc = pool.session.document().expect("the drawing");
    let page = doc.pages.get(0).expect("a page").id;
    let mut renderer = Renderer::with_shared_fonts(Arc::clone(fonts));
    let text = renderer.shape_text(doc, page, pool.frame).expect("the name laid out");
    text.laid.lines.iter().map(|line| (NAME.chars().skip(line.chars.start).take(line.chars.len()).collect(), line.width)).collect()
}

/// One case: the pool `height` inches high, its name in `font`, the faces `fonts` (the engine measures and exports in them, the window draws in `drawer`'s).
/// The window's ink and the export's, and the renderer's lines.
fn case(height: f64, font: Option<&str>, fonts: &Arc<FontDb>, drawer: MakeDrawer, tag: &str) -> (Ink, Ink, Vec<(String, f64)>) {
    diacraft_engine::measure::set_measure_fonts(Some(Arc::clone(fonts)));
    let shots = std::env::var_os("POOL_HEADER_SHOTS").map(PathBuf::from);
    let temp = TempDir::new("pool-header");
    let dir = shots.clone().unwrap_or_else(|| temp.path().to_path_buf());
    let mut p = pool(height, font);
    let lines = laid_lines(&p, fonts);
    let width = number(&mut p.session, p.frame, "TxtWidth");
    let measured = number(&mut p.session, p.frame, "TEXTWIDTH(TheText)");
    let exported = export_ink(&mut p, &dir, &format!("export-{tag}.png"));
    let shown = window_ink(p, drawer, shots.map(|d| d.join(format!("window-{tag}.png"))));
    eprintln!(
        "pool header {tag}: block {width:.4} in, TEXTWIDTH {measured:.4} in (margins in), renderer lines {lines:?}, export {exported:?}, window {shown:?}"
    );
    (shown, exported, lines)
}

/// The faces each line of the pool's name is set in, as the renderer lays it out with `fonts`: the family, and whether the face itself is
/// bold (not made up).
fn laid_faces(pool: &Pool, fonts: &Arc<FontDb>) -> Vec<(String, bool)> {
    let doc = pool.session.document().expect("the drawing");
    let page = doc.pages.get(0).expect("a page").id;
    let mut renderer = Renderer::with_shared_fonts(Arc::clone(fonts));
    let text = renderer.shape_text(doc, page, pool.frame).expect("the name laid out");
    text.laid.lines.iter().flat_map(|line| line.runs.iter().map(|run| (run.face.family().to_owned(), run.face.is_bold()))).collect()
}

/// The window and the export agree on a pool's name in the bundled faces, where it breaks and where it fits: the theme's DejaVu Sans Bold
/// breaks "Customer" in a pool 0.9 inch high into "Custom" and "er", and holds it on one line in a pool 1.25 inch high.
#[test]
fn a_pool_header_is_laid_out_in_the_window_as_the_export_lays_it_out() {
    let fonts = Arc::new(FontDb::bundled());
    for (height, lines, tag) in [(0.9, vec!["Custom", "er"], "bundled-0.9"), (1.25, vec!["Customer"], "bundled-1.25")] {
        let (shown, exported, laid) = case(height, None, &fonts, bundled_drawer(), tag);
        let words: Vec<&str> = laid.iter().map(|(w, _)| w.as_str()).collect();
        assert_eq!(words, lines, "{tag}: the renderer's lines of the name: {laid:?}");
        assert_eq!(exported.lines, lines.len(), "{tag}: the export shows the name in {} line(s): {exported:?}", lines.len());
        assert_eq!(shown.lines, exported.lines, "{tag}: the window shows the name in as many lines as the export: {shown:?} against {exported:?}");
        assert!(
            (shown.across - exported.across).abs() < 0.04,
            "{tag}: the name reaches as far across the strip in the window as in the export: {shown:?} against {exported:?}"
        );
    }
}

/// A pool of the BPMN Diagram template names its words in the theme's DejaVu Sans, and they are set in DejaVu Sans Bold itself, not a
/// stand-in, with the bundled faces alone and with a machine's faces that do not include it: the face every build carries answers the
/// name. The name breaks at the same place in both.
#[test]
fn an_inkstone_pool_name_is_set_in_dejavu_sans_with_and_without_the_machines_faces() {
    let machine = TempDir::new("pool-header-machine");
    std::fs::write(machine.file("other.ttf"), diacraft_fonts::synth::SynthFont::new("Other Sans").ascii(500).build()).expect("a face of the machine");
    let without = Arc::new(FontDb::with_font_dirs(&[machine.path().to_path_buf()]));
    assert!(without.families().iter().any(|f| f == "Other Sans"), "the machine's face is read: {:?}", without.families());
    for (fonts, tag) in [(Arc::new(FontDb::bundled()), "bundled"), (without, "a machine without DejaVu Sans")] {
        diacraft_engine::measure::set_measure_fonts(Some(Arc::clone(&fonts)));
        let mut p = pool(0.9, None);
        assert_eq!(p.session.execute("sheet.evaluate", &json!({"id": p.frame, "page": 1, "formula": "Char.Font"})).unwrap()["value"], "DejaVu Sans");
        let faces = laid_faces(&p, &fonts);
        assert!(!faces.is_empty() && faces.iter().all(|(family, bold)| family == "DejaVu Sans" && *bold), "{tag}: {faces:?}");
        let words: Vec<String> = laid_lines(&p, &fonts).into_iter().map(|(w, _)| w).collect();
        assert_eq!(words, ["Custom", "er"], "{tag}");
        // The engine measures the name in the same face: 0.903 inch of words, the two margins of 4 pt and the space the end of the text measures
        // as, 0.058 inch.
        let measured = number(&mut p.session, p.frame, "TEXTWIDTH(TheText)");
        assert!((measured - 1.0724).abs() < 0.002, "{tag}: TEXTWIDTH {measured}");
    }
}

/// The same reading in the machine's own faces, for a person to compare the numbers of the two sides on one machine: it prints them and
/// asserts that the window and the export agree. Which faces the machine has may decide where the name breaks, so this is no test of the gate.
#[test]
#[ignore = "reads the machine's faces: run by hand to print both sides' measures"]
fn a_look_at_a_pool_header_in_the_machines_faces() {
    let fonts = Arc::new(FontDb::system_and_bundled());
    for (height, tag) in [(0.9, "system-0.9"), (1.0, "system-1.0")] {
        let (shown, exported, laid) = case(height, None, &fonts, system_drawer(), tag);
        assert_eq!(shown.lines, exported.lines, "{tag}: {shown:?} against {exported:?}, renderer {laid:?}");
        assert_eq!(laid.len(), exported.lines, "{tag}: {laid:?} against {exported:?}");
    }
}
