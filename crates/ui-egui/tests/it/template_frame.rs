//! File > New draws every template's picture inside the Quayside Folio frame, a 400 by 300 design scaled to the tile and to the detail page. The templates that have
//! one of the frame's six diagram subjects show it, and the others show the plain picture of their category inside the same frame.
//!
//! The window is driven from its real entry point (the File tab, then New in the rail), and what is checked is what the frame painted: the geometry of the shapes,
//! and the colours the frame's triangles put at points of the design.

use diacraft_engine::template;
use diacraft_ui_egui::{template_art, template_previews};
use egui::epaint::{ClippedPrimitive, ClippedShape, ColorMode, PathShape, Primitive, RectShape, Vertex};
use egui::{Color32, Key, Modifiers, Pos2, Rect, Shape, StrokeKind, Vec2, pos2, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

use crate::editing::{edit_window, key};
use crate::support::{Rest, Window, press, run_command};

/// The frame's colours, as the design gives them.
const PAPER: Color32 = Color32::from_rgb(0xEF, 0xE9, 0xDC);
const INK: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0C);
const TEAL: Color32 = Color32::from_rgb(0x00, 0x7A, 0x8C);
const MIST: Color32 = Color32::from_rgb(0xC3, 0xDC, 0xD6);
const RUST: Color32 = Color32::from_rgb(0xAE, 0x65, 0x49);

/// The subjects the board shows. A template shows one, or the plain picture of its category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Subject {
    Flowchart,
    Swimlanes,
    Network,
    OrgChart,
}

/// The subject each template that has one is given, by its id (`template.list`). A building plan and a timeline have no template yet: the painter's own tests hold
/// those two.
/// Points of the 400 by 300 design that lie well inside a fill of the subject, with the colour of that fill.
fn marks(subject: Subject) -> &'static [Fill] {
    match subject {
        Subject::Flowchart => &[(200.0, 89.0, MIST), (200.0, 171.0, RUST), (119.0, 234.0, TEAL), (281.0, 234.0, TEAL)],
        Subject::Swimlanes => {
            &[(57.0, 99.0, MIST), (113.0, 98.0, TEAL), (192.0, 98.0, MIST), (238.0, 161.0, RUST), (319.0, 161.0, TEAL), (319.0, 225.0, MIST)]
        }
        Subject::Network => {
            &[(200.0, 169.0, TEAL), (200.0, 89.0, MIST), (117.0, 152.0, MIST), (283.0, 152.0, MIST), (147.0, 232.0, MIST), (253.0, 232.0, MIST)]
        }
        Subject::OrgChart => &[
            (200.0, 86.0, TEAL),
            (120.0, 167.0, MIST),
            (280.0, 167.0, MIST),
            (83.0, 239.0, TEAL),
            (157.0, 239.0, TEAL),
            (243.0, 239.0, TEAL),
            (317.0, 239.0, TEAL),
        ],
    }
}

/// The last frame as triangles, to say what colour it put at a point. Text and pictures take their colours from a texture, and are left out.
struct Painted(Vec<ClippedPrimitive>);

impl Painted {
    fn of(w: &Window) -> Painted {
        let output = w.output();
        Painted::from_frame(&w.ctx, output.shapes.clone(), output.pixels_per_point)
    }

    fn from_frame(ctx: &egui::Context, shapes: Vec<ClippedShape>, pixels_per_point: f32) -> Painted {
        // A small circle is drawn as a picture of a disc from the font atlas, which has no flat triangles to look at: ask for the triangles.
        ctx.tessellation_options_mut(|options| options.prerasterized_discs = false);
        Painted(ctx.tessellate(shapes, pixels_per_point))
    }

    /// The colour at `pos`: the flat triangles over it, each inside its own clip rectangle, laid over one another in the order painted.
    fn at(&self, pos: Pos2) -> [f32; 3] {
        let mut seen = [0.0_f32; 4];
        for ClippedPrimitive { clip_rect, primitive } in &self.0 {
            let Primitive::Mesh(mesh) = primitive else { continue };
            if !clip_rect.contains(pos) {
                continue;
            }
            for corners in mesh.indices.as_chunks::<3>().0 {
                let v: Vec<Vertex> = corners.iter().filter_map(|i| mesh.vertices.get(*i as usize).copied()).collect();
                if v.len() != 3 || v[0].uv != v[1].uv || v[1].uv != v[2].uv {
                    continue;
                }
                let (a, b, c) = (v[0].pos, v[1].pos, v[2].pos);
                let det = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
                if det.abs() < 1.0e-9 {
                    continue;
                }
                let wa = ((b.x - pos.x) * (c.y - pos.y) - (b.y - pos.y) * (c.x - pos.x)) / det;
                let wb = ((c.x - pos.x) * (a.y - pos.y) - (c.y - pos.y) * (a.x - pos.x)) / det;
                let wc = 1.0 - wa - wb;
                if wa < -1.0e-4 || wb < -1.0e-4 || wc < -1.0e-4 {
                    continue;
                }
                let colour = |k: usize| v[k].color.to_array().map(|n| f32::from(n) / 255.0);
                let (ca, cb, cc) = (colour(0), colour(1), colour(2));
                let src: Vec<f32> = (0..4).map(|k| wa * ca[k] + wb * cb[k] + wc * cc[k]).collect();
                for k in 0..4 {
                    seen[k] = src[k] + seen[k] * (1.0 - src[3]);
                }
            }
        }
        [seen[0], seen[1], seen[2]]
    }
}

fn rgb(c: Color32) -> [f32; 3] {
    [f32::from(c.r()) / 255.0, f32::from(c.g()) / 255.0, f32::from(c.b()) / 255.0]
}

/// How far two colours are apart: the largest difference of a channel.
fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f32::max)
}

/// The rectangles and the paths of a shape, the ones of a group included.
fn walk_shapes<'a>(shape: &'a Shape, rects: &mut Vec<&'a RectShape>, paths: &mut Vec<&'a PathShape>) {
    match shape {
        Shape::Rect(r) => rects.push(r),
        Shape::Path(p) => paths.push(p),
        Shape::Vec(inner) => inner.iter().for_each(|s| walk_shapes(s, rects, paths)),
        _ => {}
    }
}

/// The rectangles painted with the paper's colour that lie inside `area`.
fn paper_in_shapes(shapes: &[ClippedShape], area: Rect) -> Vec<Rect> {
    let (mut rects, mut paths) = (Vec::new(), Vec::new());
    for clipped in shapes {
        walk_shapes(&clipped.shape, &mut rects, &mut paths);
    }
    rects.iter().filter(|r| r.fill == PAPER && area.expand(0.5).contains_rect(r.rect)).map(|r| r.rect).collect()
}

/// The paper rectangles of the last frame that lie inside `area`.
fn paper_in(w: &Window, area: Rect) -> Vec<Rect> {
    paper_in_shapes(&w.output().shapes, area)
}

/// The frame painted inside `area`: exactly one sheet of paper, four wide for three high.
fn frame_in(w: &Window, area: Rect, what: &str) -> Rect {
    let found = paper_in(w, area);
    assert_eq!(found.len(), 1, "{what}: one folio sheet inside {area:?}, found {found:?}");
    let frame = found[0];
    let ratio = frame.width() / frame.height();
    assert!((ratio - 400.0 / 300.0).abs() < 0.01, "{what}: the frame keeps its 4 to 3 proportion, not {ratio}: {frame:?}");
    frame
}

/// Where the point `(x, y)` of the 400 by 300 design is on the screen, in a frame painted at `frame`.
fn design(frame: Rect, x: f32, y: f32) -> Pos2 {
    frame.min + vec2(x, y) * (frame.width() / 400.0)
}

/// The pictures (meshes with a texture of their own, as `Painter::image` paints one) painted inside `area`, each with the name of its texture.
fn pictures_in(w: &Window, area: Rect) -> Vec<(Rect, String)> {
    fn walk(shape: &Shape, out: &mut Vec<(Rect, egui::TextureId)>) {
        match shape {
            Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => out.push((mesh.calc_bounds(), mesh.texture_id)),
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &mut found);
    }
    let textures = w.ctx.tex_manager();
    let textures = textures.read();
    found
        .into_iter()
        .filter(|(at, _)| area.expand(0.5).contains_rect(*at))
        .map(|(at, id)| (at, textures.meta(id).map(|m| m.name.clone()).unwrap_or_default()))
        .collect()
}

/// The frame shows the template's own picture: one picture, of that template, inside the frame's window (21,47 to 379,275 of the design)
/// and nearly as wide. → where it is.
fn assert_picture(w: &Window, frame: Rect, id: &str) -> Rect {
    let window = Rect::from_min_max(design(frame, 21.0, 47.0), design(frame, 379.0, 275.0));
    let found = pictures_in(w, frame);
    assert_eq!(found.len(), 1, "{id}: one picture in the frame, found {found:?}");
    let (at, name) = &found[0];
    assert!(name.starts_with(&format!("template-picture-{id}-")), "{id}: the picture is the texture {name:?}");
    assert!(window.expand(0.5).contains_rect(*at), "{id}: the picture {at:?} is not inside the window {window:?}");
    assert!(at.width() >= window.width() * 0.9, "{id}: the picture {at:?} does not fill the window {window:?}");
    *at
}

fn element(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The File view's New page, reached as a person reaches it: the File tab, then New in the rail.
fn file_new(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    press(&mut w, "tab.File");
    w.rest();
    press(&mut w, "backstage.New");
    w.rest();
    w
}

/// A window tall and wide enough to show every tile at once, so that every tile's pixels can be probed.
const ALL_TILES: [f32; 2] = [1500.0, 3400.0];

/// The colour at design point `(x, y)` of a frame is the colour `want`.
fn assert_colour(painted: &Painted, frame: Rect, (x, y, want): (f32, f32, Color32), what: &str) {
    let got = painted.at(design(frame, x, y));
    assert!(apart(got, rgb(want)) < 0.05, "{what}: the design point ({x}, {y}) is {got:?}, not {:?}", rgb(want));
}

/// The frame's furniture, which every template's frame carries: the ink perimeter, the teal rule under the top, the ink baseline, the corner mark at the upper
/// right and the teal mark at the upper left. Thin lines are looked for within a point or so of where the design puts them.
fn assert_furniture(painted: &Painted, frame: Rect, what: &str) {
    let near = |x: f32, y: f32, across: Vec2, ok: &dyn Fn([f32; 3]) -> bool| {
        let at = design(frame, x, y);
        (-6..=6).any(|step| ok(painted.at(at + across * (step as f32 * 0.25))))
    };
    let darker = |c: [f32; 3]| c[0] + c[1] + c[2] < rgb(PAPER).iter().sum::<f32>() - 0.45;
    let teal = |c: [f32; 3]| c[2] - c[0] > 0.12;
    assert!(near(0.9, 150.0, vec2(1.0, 0.0), &darker), "{what}: no ink on the left edge");
    assert!(near(399.1, 150.0, vec2(1.0, 0.0), &darker), "{what}: no ink on the right edge");
    assert!(near(200.0, 0.9, vec2(0.0, 1.0), &darker), "{what}: no ink on the top edge");
    assert!(near(200.0, 299.1, vec2(0.0, 1.0), &darker), "{what}: no ink on the bottom edge");
    assert!(near(200.0, 33.0, vec2(0.0, 1.0), &teal), "{what}: no teal rule at y = 33");
    assert!(near(200.0, 284.0, vec2(0.0, 1.0), &darker), "{what}: no ink baseline at y = 284");
    assert!(near(375.0, 12.0, vec2(0.0, 1.0), &darker), "{what}: no corner mark's top at the upper right");
    assert!(near(385.0, 18.0, vec2(1.0, 0.0), &darker), "{what}: no corner mark's side at the upper right");
    assert_colour(painted, frame, (22.0, 18.5, TEAL), what);
    assert_colour(painted, frame, (49.0, 19.0, TEAL), what);
    // The paper between the marks and the diagram's window.
    assert_colour(painted, frame, (200.0, 20.0, PAPER), what);
}

/// File > New frames every template's picture, above its name, inside its tile; the Blank drawing tile is no template and keeps its plain page.
#[test]
fn file_new_frames_every_listed_template_in_the_quayside_folio() {
    let mut w = file_new(ALL_TILES);
    press(&mut w, "backstage.heading.Templates");
    w.rest();
    let painted = Painted::of(&w);
    let listed = template::templates();
    assert!(!listed.is_empty());
    for t in listed.iter().filter(|t| t.id != "blank_drawing") {
        let tile = element(&w, &format!("backstage.tile.template.{}", t.id));
        let frame = frame_in(&w, tile, t.id);
        assert!(frame.width() >= 100.0, "{}: the picture is large enough to read: {frame:?}", t.id);
        // Above the name, which is the first line of text under the picture.
        let name_top = text_top(&w, tile, t.name);
        assert!(frame.bottom() <= name_top, "{}: the frame {frame:?} runs into the name at {name_top}", t.id);
        // Inside the tile with room for its hover and focus border.
        assert!(tile.shrink(3.0).contains_rect(frame), "{}: the frame {frame:?} covers the tile's border {tile:?}", t.id);
        assert_furniture(&painted, frame, t.id);
    }
    assert!(w.state().element("backstage.tile.blank").is_some());
}

/// The top of the line of text `words` painted inside `area`.
fn text_top(w: &Window, area: Rect, words: &str) -> f32 {
    fn walk(shape: &Shape, area: Rect, words: &str, out: &mut Vec<f32>) {
        match shape {
            Shape::Text(t) => {
                let r = t.galley.rect.translate(t.pos.to_vec2());
                // A name too long for its tile is cut and ends in an ellipsis.
                let shown = t.galley.job.text.trim_end_matches('\u{2026}');
                if area.contains(r.center()) && !shown.is_empty() && words.starts_with(shown) {
                    out.push(r.top());
                }
            }
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, area, words, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, area, words, &mut out);
    }
    out.into_iter().reduce(f32::min).unwrap_or_else(|| panic!("`{words}` is not written in {area:?}"))
}

/// A template with a subject shows it: its fills stand where the design puts them. A template with none shows a plain picture of its category inside the frame.
#[test]
fn each_template_shows_the_subject_the_design_gives_it_and_the_others_show_the_plain_picture() {
    let mut w = file_new(ALL_TILES);
    press(&mut w, "backstage.heading.Templates");
    w.rest();
    let painted = Painted::of(&w);
    let (mut with_subject, mut pictured) = (0, 0);
    for t in template::templates().iter().filter(|t| t.id != "blank_drawing") {
        let frame = frame_in(&w, element(&w, &format!("backstage.tile.template.{}", t.id)), t.id);
        // A template with a picture of its own shows it in place of the frame's diagram.
        if template_previews::png(t.id).is_some() {
            assert_picture(&w, frame, t.id);
            pictured += 1;
            continue;
        }
        match template_art::subject_for(t.id, t.category) {
            Some(subject) => {
                with_subject += 1;
                for mark in subject_probes(subject).0 {
                    assert_colour(&painted, frame, *mark, t.id);
                }
            }
            None => {
                // The plain picture of a category stands in the diagram window (21,47 to 379,275), and is not the paper alone.
                let window = Rect::from_min_max(design(frame, 21.0, 47.0), design(frame, 379.0, 275.0));
                let drawn = (0..40).flat_map(|i| (0..30).map(move |j| (i, j))).any(|(i, j)| {
                    let at = window.min + vec2((i as f32 + 0.5) / 40.0 * window.width(), (j as f32 + 0.5) / 30.0 * window.height());
                    apart(painted.at(at), rgb(PAPER)) > 0.1
                });
                assert!(drawn, "{}: the window of the frame is empty", t.id);
                // The flowchart's rust decision belongs to the flowchart subject alone.
                assert!(apart(painted.at(design(frame, 200.0, 171.0)), rgb(RUST)) > 0.05, "{}: shows the flowchart subject", t.id);
            }
        }
    }
    assert!(with_subject + pictured >= 5, "the listed templates with a subject {with_subject}, with a picture {pictured}");
    assert_eq!(pictured, template_previews::all().count(), "every template with a picture shows it");
    assert!(marks(Subject::Flowchart).iter().all(|(_, _, c)| *c != INK), "the marks are fills");
}

/// The detail of a template shows the same frame, larger, with the subject, inside its picture, in a wide window and a narrow one.
#[test]
fn the_detail_of_a_template_shows_the_framed_picture_in_wide_and_narrow_windows() {
    for size in [[1280.0, 900.0], [700.0, 600.0], [320.0, 480.0]] {
        for (id, subject) in [("basic_flowchart", Subject::Flowchart), ("cross_functional_flowchart", Subject::Swimlanes)] {
            let mut w = file_new(size);
            run_command(&mut w, "window.templateDetail", serde_json::json!({ "template": id }));
            let picture = element(&w, "backstage.detail.picture");
            let frame = frame_in(&w, picture, id);
            assert!(frame.width() >= picture.width() * 0.8, "{id} at {size:?}: the frame fills its picture: {frame:?} in {picture:?}");
            assert!(picture.right() <= size[0] + 0.5 && frame.right() <= size[0] + 0.5, "{id} at {size:?}");
            let painted = Painted::of(&w);
            assert_furniture(&painted, frame, id);
            if template_previews::png(id).is_some() {
                assert_picture(&w, frame, id);
                continue;
            }
            for mark in marks(subject) {
                assert_colour(&painted, frame, *mark, id);
            }
        }
    }
}

/// A template with a picture of its own shows it on its tile at the picture's own pixels (112 by 70 at 100%), inside the frame's window, and the frame's
/// furniture around it.
#[test]
fn every_template_with_a_picture_shows_it_on_its_tile_at_its_own_pixels() {
    let mut w = file_new(ALL_TILES);
    press(&mut w, "backstage.heading.Templates");
    w.rest();
    let painted = Painted::of(&w);
    let mut shown = 0;
    for (id, _) in template_previews::all() {
        let frame = frame_in(&w, element(&w, &format!("backstage.tile.template.{id}")), id);
        let at = assert_picture(&w, frame, id);
        assert_eq!((at.width(), at.height()), (112.0, 70.0), "{id}: the small picture at its own pixels");
        assert_eq!((at.min.x.fract(), at.min.y.fract()), (0.0, 0.0), "{id}: on whole pixels: {at:?}");
        assert_furniture(&painted, frame, id);
        shown += 1;
    }
    assert!(shown > 0, "no template has a picture");
}

/// The tiles of the sample templates as File > New shows them, at 100% and at 200%, written to the folder `TEMPLATE_PICTURES_DUMP`
/// names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the New screen's tiles to TEMPLATE_PICTURES_DUMP, for a person to look at"]
fn a_look_at_the_templates_pictures() {
    use crate::stencils::{Textures, paint, save_png};
    const SAMPLE: [&str; 8] = [
        "basic_flowchart",
        "cross_functional_flowchart",
        "uml_class",
        "crows_foot",
        "basic_network",
        "organization_chart",
        "floor_plan",
        "raised_bed_garden",
    ];
    let dir = std::path::PathBuf::from(std::env::var_os("TEMPLATE_PICTURES_DUMP").expect("TEMPLATE_PICTURES_DUMP names the folder to write to"));
    // The pixels of `rect` (points) of a frame painted at `ppp`.
    let crop = |(width, _, pixels): &(usize, usize, Vec<[f32; 4]>), rect: Rect, ppp: f32| -> (usize, usize, Vec<[f32; 4]>) {
        let (x0, y0) = ((rect.min.x * ppp).round() as usize, (rect.min.y * ppp).round() as usize);
        let (w, h) = ((rect.width() * ppp).round() as usize, (rect.height() * ppp).round() as usize);
        let mut out = Vec::with_capacity(w * h);
        for y in y0..y0 + h {
            out.extend_from_slice(&pixels[y * width + x0..y * width + x0 + w]);
        }
        (w, h, out)
    };
    // Tiles side by side, four to a row, on grey.
    let sheet = |tiles: &[(usize, usize, Vec<[f32; 4]>)]| -> (usize, usize, Vec<[f32; 4]>) {
        let gap = 12;
        let (tw, th) = (tiles[0].0, tiles[0].1);
        let rows = tiles.len().div_ceil(4);
        let (w, h) = (4 * (tw + gap) + gap, rows * (th + gap) + gap);
        let mut out = vec![[0.5_f32, 0.5, 0.5, 1.0]; w * h];
        for (n, (_, _, px)) in tiles.iter().enumerate() {
            let (x0, y0) = (gap + (n % 4) * (tw + gap), gap + (n / 4) * (th + gap));
            for y in 0..th {
                out[(y0 + y) * w + x0..(y0 + y) * w + x0 + tw].copy_from_slice(&px[y * tw..(y + 1) * tw]);
            }
        }
        (w, h, out)
    };
    for (ppp, size, heading, name) in [(1.0_f32, ALL_TILES, "Templates", "1x"), (2.0, [1500.0, 1000.0], "Featured", "2x")] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
            .with_clock(diacraft_ui_egui::clock::Clock::manual())
            .with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline());
        let mut w = egui_kittest::Harness::builder()
            .with_size(size)
            .with_pixels_per_point(ppp)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app);
        w.rest();
        press(&mut w, "tab.File");
        w.rest();
        press(&mut w, "backstage.New");
        w.rest();
        press(&mut w, &format!("backstage.heading.{heading}"));
        w.rest();
        assert_eq!(w.state().ui_panics(), 0, "the window met no panic");
        let frame = paint(&w, &textures);
        save_png(&dir.join(format!("new-{}-{name}.png", heading.to_ascii_lowercase())), frame.clone());
        let tiles: Vec<_> = SAMPLE
            .iter()
            .filter_map(|id| w.state().element(&format!("backstage.tile.template.{id}")).map(|e| e.rect))
            .filter(|r| r.max.x <= size[0] && r.max.y <= size[1])
            .map(|r| crop(&frame, r, ppp))
            .collect();
        assert!(!tiles.is_empty(), "{name}: no sample tile is drawn");
        save_png(&dir.join(format!("contact-sheet-{name}.png")), sheet(&tiles));
    }
}

/// The frames fit their tiles and clear their names however narrow the window is.
#[test]
fn the_frames_fit_their_tiles_at_every_window_size() {
    for size in [[1280.0, 800.0], [700.0, 600.0], [480.0, 480.0], [320.0, 480.0]] {
        let w = file_new(size);
        let featured: Vec<_> = template::FEATURED.iter().filter_map(|id| template::find(id)).filter(|t| t.id != "blank_drawing").collect();
        let mut checked = 0;
        for t in &featured {
            let tile = element(&w, &format!("backstage.tile.template.{}", t.id));
            let frame = frame_in(&w, tile, t.id);
            assert!(tile.shrink(3.0).contains_rect(frame), "{}: {frame:?} does not fit {tile:?} at {size:?}", t.id);
            assert!(frame.bottom() <= text_top(&w, tile, t.name), "{}: {frame:?} runs into the name at {size:?}", t.id);
            checked += 1;
        }
        assert_eq!(checked, featured.len());
    }
}

/// The tiles still take the keyboard in their order, a focused tile keeps its border outside its frame, and Enter opens its detail as a click does.
#[test]
fn a_framed_tile_keeps_the_keyboard_focus_and_enter_opens_its_detail() {
    let mut w = file_new(ALL_TILES);
    let focused = |w: &Window| w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label());
    let mut order = Vec::new();
    for _ in 0..80 {
        key(&mut w, Key::Tab, Modifiers::NONE);
        if let Some(label) = focused(&w) {
            order.push(label);
        }
        if order.last().is_some_and(|l| l == "Basic Flowchart") {
            break;
        }
    }
    let at = |name: &str| order.iter().position(|l| l == name).unwrap_or_else(|| panic!("Tab never reached `{name}`: {order:?}"));
    assert!(at("Blank Drawing") < at("Basic Flowchart"), "{order:?}");
    if template::find("basic_diagram").is_some() {
        assert!(at("Basic Diagram") < at("Blank Drawing"));
    }
    // The focused tile's border is painted, and its frame lies inside it.
    let tile = element(&w, "backstage.tile.template.basic_flowchart");
    let frame = frame_in(&w, tile, "basic_flowchart");
    assert!(tile.shrink(3.0).contains_rect(frame), "{frame:?} in {tile:?}");
    let t = diacraft_ui_egui::theme::Tokens::get(&w.ctx);
    let edge = Painted::of(&w).at(pos2(tile.left() + 1.0, tile.center().y));
    assert!(apart(edge, rgb(t.accent)) < 0.15, "the focused tile has its accent border: {edge:?}");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(w.state().element("backstage.detail").is_some(), "Enter opens the detail");
    let picture = element(&w, "backstage.detail.picture");
    frame_in(&w, picture, "detail");
}

// ---- the painter itself, for every subject (a building plan and a timeline have no template yet) ------------------------------------------

/// The six subjects of the board, with the board cell each is, and the two of DiaCraft's own for its garden and panel templates.
const BOARD: [(&str, template_art::Subject); 8] = [
    ("R1 C1 flowchart", template_art::Subject::Flowchart),
    ("R1 C2 swimlanes", template_art::Subject::Swimlanes),
    ("R1 C3 network", template_art::Subject::Network),
    ("R2 C1 org chart", template_art::Subject::OrgChart),
    ("R2 C2 floor plan", template_art::Subject::FloorPlan),
    ("R2 C3 timeline", template_art::Subject::Timeline),
    ("raised bed", template_art::Subject::RaisedBed),
    ("electrical panel", template_art::Subject::ElectricalPanel),
];

/// A point of the design with the colour of the fill there.
type Fill = (f32, f32, Color32);

/// The fills of a subject at points well inside them, and the points where a line of its structure lies (dark, within a point).
fn subject_probes(subject: template_art::Subject) -> (&'static [Fill], &'static [(f32, f32)]) {
    use template_art::Subject as S;
    match subject {
        // The connector under the step; the two branches.
        S::Flowchart => (marks(Subject::Flowchart), &[(200.0, 122.0), (141.0, 171.0), (258.0, 171.0), (280.5, 192.0)]),
        // The lane separators, the header column's edge, and the connector across the lanes.
        S::Swimlanes => (marks(Subject::Swimlanes), &[(150.0, 129.0), (150.0, 191.5), (73.0, 215.0), (238.25, 117.0)]),
        // The spokes.
        S::Network => (marks(Subject::Network), &[(200.0, 125.0), (158.0, 160.75), (241.0, 160.75)]),
        // The bus.
        S::OrgChart => (marks(Subject::OrgChart), &[(160.0, 127.5), (120.0, 140.0), (100.0, 205.5), (260.0, 205.5)]),
        // The rooms' floors and walls are paper, the door sweeps mist; the wall faces ink.
        S::FloorPlan => (
            &[
                (140.0, 117.0, PAPER),
                (260.0, 215.0, PAPER),
                (211.0, 115.5, MIST),
                (118.0, 155.0, MIST),
                (165.0, 241.0, MIST),
                (268.0, 241.0, MIST),
                // The openings of the outer doors are open.
                (161.5, 252.5, PAPER),
                (264.0, 252.5, PAPER),
            ],
            &[(77.5, 140.0), (160.0, 69.5), (83.5, 120.0), (197.5, 90.0), (322.5, 200.0), (216.0, 252.5)],
        ),
        // The bed's timber frame and soil, a plant of each of the three rows and a picture of the key; the edges of the bed, the soil and the key, and a line of an entry.
        S::RaisedBed => (
            &[
                (48.0, 160.0, RUST),
                (118.0, 189.0, MIST),
                (112.0, 118.0, TEAL),
                (86.0, 173.0, TEAL),
                (138.0, 208.0, TEAL),
                (296.0, 112.0, TEAL),
                (345.0, 190.0, PAPER),
            ],
            &[(40.0, 160.0), (150.0, 95.0), (280.0, 160.0), (327.0, 108.0)],
        ),
        // The enclosure, its main breaker, a single and a double breaker, a spare space and the load; the enclosure's edge, the bus, the load's connector and the switch.
        S::ElectricalPanel => (
            &[
                (126.0, 100.0, MIST),
                (170.0, 85.0, TEAL),
                (156.0, 108.0, TEAL),
                (156.0, 161.0, RUST),
                (156.0, 192.0, MIST),
                (204.0, 108.0, TEAL),
                (336.0, 150.0, TEAL),
            ],
            &[(150.0, 70.0), (180.0, 120.0), (272.0, 127.0), (50.0, 200.0)],
        ),
        // The labels, the milestones, the axis between two of them and a stem.
        S::Timeline => (
            &[
                (61.5, 94.0, TEAL),
                (200.0, 94.0, TEAL),
                (338.5, 94.0, TEAL),
                (130.75, 225.0, MIST),
                (269.25, 225.0, MIST),
                (61.5, 159.0, MIST),
                (200.0, 159.0, MIST),
                (338.5, 159.0, MIST),
            ],
            &[(96.0, 159.0), (165.0, 159.0), (61.5, 128.0), (130.75, 190.0), (305.0, 159.0)],
        ),
    }
}

/// One frame of a context of its own that paints `subject` (or, with none, the empty frame) into `area`.
fn headless(area: Rect, subject: Option<template_art::Subject>) -> (egui::Context, egui::FullOutput) {
    let ctx = egui::Context::default();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 1000.0));
    let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
    let mut output = ctx.run_ui(input, |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        match subject {
            Some(subject) => template_art::paint(&painter, area, subject),
            None => {
                let _ = template_art::paint_empty(&painter, area);
            }
        }
    });
    output.textures_delta.clear();
    (ctx, output)
}

/// The widths of the strokes painted by a shape, the ones of a group included; a stroke of no width is no line.
fn stroke_widths(shape: &Shape, out: &mut Vec<f32>) {
    match shape {
        Shape::Rect(r) => out.push(r.stroke.width),
        Shape::Circle(c) => out.push(c.stroke.width),
        Shape::Path(p) => out.push(p.stroke.width),
        Shape::CubicBezier(c) => out.push(c.stroke.width),
        Shape::Vec(inner) => inner.iter().for_each(|s| stroke_widths(s, out)),
        _ => {}
    }
}

/// No line of a picture is thinner than a pixel of the screen, so that the design's ink stays ink on a small tile; at larger sizes each line is the sheet's width at the
/// picture's scale.
#[test]
fn a_small_picture_keeps_its_lines_a_screen_pixel_wide_and_a_large_one_the_sheets_widths() {
    let widths = |size: Vec2, ppp: f32, subject: template_art::Subject| {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(ppp);
        let area = Rect::from_min_size(Pos2::ZERO, size);
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 1000.0))), ..Default::default() };
        let mut found = Vec::new();
        // A change of the pixels to a point takes effect on the next frame.
        for _ in 0..2 {
            let mut output = ctx.run_ui(input.clone(), |ui| {
                template_art::paint(&ui.ctx().layer_painter(egui::LayerId::background()), area, subject);
            });
            output.textures_delta.clear();
            assert_eq!(output.pixels_per_point, ctx.pixels_per_point());
            found.clear();
            output.shapes.iter().for_each(|s| stroke_widths(&s.shape, &mut found));
        }
        assert_eq!(ctx.pixels_per_point(), ppp);
        found.retain(|w| *w > 0.0);
        found
    };
    for (name, subject) in BOARD {
        for ppp in [1.0, 2.0] {
            let thin = widths(vec2(128.0, 96.0), ppp, subject);
            assert!(!thin.is_empty() && thin.iter().all(|w| *w >= 1.0 / ppp - 1.0e-4), "{name} at {ppp} pixels to a point: {thin:?}");
        }
        // Twice the sheet: the frame's edge and rule are four wide, its baseline and the diagrams' lines twice theirs, and nothing is thinner than the baseline.
        let large = widths(vec2(800.0, 600.0), 1.0, subject);
        assert!(large.contains(&4.0) && large.contains(&2.0), "{name}: {large:?}");
        assert!(large.iter().all(|w| [2.0, 3.0, 4.0].contains(w)), "{name}: the sheet's own widths, {large:?}");
    }
}

/// Every subject paints the frame and its diagram, inside the frame, at the smallest and larger sizes and in areas wider or taller than the frame's proportion.
#[test]
fn every_subject_paints_the_frame_and_its_diagram_at_small_and_large_sizes() {
    // The gallery tile's picture, the detail's picture, a large one, one too wide and one too tall for the proportion.
    for size in [vec2(128.0, 96.0), vec2(200.0, 150.0), vec2(800.0, 600.0), vec2(300.0, 100.0), vec2(100.0, 300.0)] {
        let area = Rect::from_min_size(pos2(40.0, 30.0), size);
        let scale = (size.x / 400.0).min(size.y / 300.0);
        let frame = Rect::from_center_size(area.center(), vec2(400.0, 300.0) * scale);
        for (name, subject) in BOARD {
            let what = format!("{name} at {size:?}");
            let (ctx, output) = headless(area, Some(subject));
            let painted = Painted::from_frame(&ctx, output.shapes.clone(), output.pixels_per_point);
            let sheet = paper_in_shapes(&output.shapes, area);
            assert_eq!(sheet.len(), 1, "{what}: one sheet");
            assert!((sheet[0].min - frame.min).length() < 0.01 && (sheet[0].max - frame.max).length() < 0.01, "{what}: {:?} for {frame:?}", sheet[0]);
            for clipped in &output.shapes {
                let bounds = clipped.shape.visual_bounding_rect();
                assert!(bounds == Rect::NOTHING || frame.expand(0.51).contains_rect(bounds), "{what}: {bounds:?} leaves the frame {frame:?}");
            }
            assert_furniture(&painted, frame, &what);
            let (fills, lines) = subject_probes(subject);
            for mark in fills {
                assert_colour(&painted, frame, *mark, &what);
            }
            for &(x, y) in lines {
                let at = design(frame, x, y);
                let dark = |c: [f32; 3]| c[0] + c[1] + c[2] < rgb(PAPER).iter().sum::<f32>() - 0.45;
                let found = (-4..=4).any(|step| {
                    let by = step as f32 * 0.25;
                    dark(painted.at(at + vec2(by, 0.0))) || dark(painted.at(at + vec2(0.0, by)))
                });
                assert!(found, "{what}: no line at ({x}, {y})");
            }
        }
    }
}

/// The empty frame is the furniture and nothing else, and it answers the diagram's window; an area with no room, or none that is a number, paints nothing.
#[test]
fn the_empty_frame_answers_its_window_and_a_picture_with_no_room_paints_nothing() {
    let area = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0));
    let ctx = egui::Context::default();
    let mut got = None;
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        got = template_art::paint_empty(&painter, area);
    });
    output.textures_delta.clear();
    let (window, ink) = got.expect("the frame has room");
    assert_eq!(window, Rect::from_min_max(pos2(21.0, 47.0), pos2(379.0, 275.0)));
    assert!(ink.width > 0.0 && ink.color == INK);
    for bad in [
        Rect::from_min_size(Pos2::ZERO, vec2(0.0, 100.0)),
        Rect::from_min_size(Pos2::ZERO, vec2(100.0, -3.0)),
        Rect::from_min_size(Pos2::ZERO, vec2(f32::NAN, 100.0)),
        Rect::NOTHING,
        Rect::EVERYTHING,
    ] {
        let (_, output) = headless(bad, Some(template_art::Subject::Flowchart));
        assert!(paper_in_shapes(&output.shapes, Rect::EVERYTHING).is_empty(), "{bad:?} paints nothing");
    }
}

/// The frame's marks stand exactly where the design's sheet puts them, at the sheet's own size.
#[test]
fn the_frames_marks_stand_where_the_sheet_puts_them() {
    let area = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0));
    let (_, output) = headless(area, None);
    let mut rects = Vec::new();
    let mut paths = Vec::new();
    for clipped in &output.shapes {
        walk_shapes(&clipped.shape, &mut rects, &mut paths);
    }
    let rect =
        |r: Rect, fill: Color32| rects.iter().find(|s| s.rect == r && s.fill == fill).unwrap_or_else(|| panic!("no rectangle {r:?}: {rects:?}"));
    // The paper, with its ink edge two wide inside it.
    let sheet = rect(area, PAPER);
    assert_eq!((sheet.stroke.width, sheet.stroke.color, sheet.stroke_kind), (2.0, INK, StrokeKind::Inside));
    // The upper left box: (13, 13) to (32, 24), corners of 2.
    let mark = rect(Rect::from_min_max(pos2(13.0, 13.0), pos2(32.0, 24.0)), TEAL);
    assert_eq!(mark.corner_radius, egui::CornerRadius::same(2));
    let line = |points: &[(f32, f32)], width: f32, colour: Color32| {
        let want: Vec<Pos2> = points.iter().map(|&(x, y)| pos2(x, y)).collect();
        let found = paths.iter().any(|p| p.points == want && p.stroke.width == width && matches!(p.stroke.color, ColorMode::Solid(c) if c == colour));
        assert!(found, "no line {points:?} {width} wide in {colour:?}: {paths:?}");
    };
    line(&[(32.0, 19.0), (43.0, 19.0)], 2.0, TEAL);
    line(&[(12.0, 33.0), (387.0, 33.0)], 2.0, TEAL);
    line(&[(12.0, 284.0), (387.0, 284.0)], 1.0, INK);
    line(&[(366.0, 12.0), (385.0, 12.0), (385.0, 24.0)], 2.0, INK);
    let diamond = paths.iter().find(|p| p.closed && p.fill == TEAL).expect("the teal diamond");
    for point in [pos2(43.0, 19.0), pos2(49.0, 13.0), pos2(55.0, 19.0), pos2(49.0, 25.0)] {
        assert!(diamond.points.contains(&point), "the diamond has {point:?}: {:?}", diamond.points);
    }
    assert_eq!(diamond.points.len(), 4);
}

/// Each diagram is fitted in the middle of the window: it lies within 94% of the window's width and 82% of its height, centred, and keeps clear of the frame's marks.
#[test]
fn every_diagram_fits_the_middle_of_the_window() {
    let area = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0));
    let window = Rect::from_min_max(pos2(21.0, 47.0), pos2(379.0, 275.0));
    let fit = Rect::from_center_size(window.center(), vec2(window.width() * 0.94, window.height() * 0.82));
    let furniture = headless(area, None).1.shapes.len();
    for (name, subject) in BOARD {
        let (_, output) = headless(area, Some(subject));
        assert!(output.shapes.len() > furniture, "{name}: nothing in the window");
        let diagram = output.shapes[furniture..].iter().map(|s| s.shape.visual_bounding_rect()).fold(Rect::NOTHING, Rect::union);
        // The strokes' half widths show past the geometry by less than a unit.
        assert!(fit.expand(0.1).contains_rect(diagram), "{name}: {diagram:?} does not fit {fit:?}");
        assert!((diagram.center() - window.center()).length() < 2.0, "{name}: {diagram:?} is not in the middle of {window:?}");
        assert!(diagram.width() > fit.width() * 0.6 && diagram.height() > fit.height() * 0.6, "{name}: {diagram:?} is small");
    }
}

/// Which diagram each template the engine registers shows (listed or not): the ones the design's subjects name, the flowchart for the Flowchart category, and the
/// plain picture for every other.
#[test]
fn the_registered_templates_show_the_subjects_the_design_names() {
    use template_art::{Subject as S, subject_for};
    let want = [
        ("basic_diagram", None),
        ("basic_flowchart", Some(S::Flowchart)),
        ("cross_functional_flowchart", Some(S::Swimlanes)),
        ("organization_chart", Some(S::OrgChart)),
        ("uml_class", None),
        ("uml_use_case", None),
        ("uml_sequence", None),
        ("uml_activity", None),
        ("uml_state_machine", None),
        ("uml_component", None),
        ("uml_deployment", None),
        ("bpmn_diagram", Some(S::Flowchart)),
        ("c4_diagram", None),
        ("basic_network", Some(S::Network)),
        ("floor_plan", Some(S::FloorPlan)),
        ("timeline", Some(S::Timeline)),
        ("cloud_architecture", Some(S::Network)),
        ("crows_foot", None),
        ("chen_notation", None),
        ("gane_sarson", None),
    ];
    for (id, subject) in want {
        let spec = template::registered().iter().find(|t| t.id == id).unwrap_or_else(|| panic!("{id} is no registered template"));
        assert_eq!(subject_for(spec.id, spec.category), subject, "{id}");
    }
}
