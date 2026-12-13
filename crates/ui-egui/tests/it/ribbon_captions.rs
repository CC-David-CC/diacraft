//! A caption never runs into its neighbour's: what the ribbon paints on every tab, the contextual ones too, at the widths a window takes
//! (`ribbon/controls.rs`). What is read is the text the last frame painted, not a table of the controls, so a button painted wider than the room it
//! was given is seen.

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::clock::Clock;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec::{all_tabs, tab_names};
use diacraft_ui_egui::theme::size;
use egui::{Rect, Shape, vec2};
use serde_json::json;

use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, drawing_window, elements_named, run_command};

/// The height of the test window: tall enough for the ShapeSheet window under the drawing.
const HEIGHT: f32 = 900.0;

/// The room a ribbon body keeps from the window's edges: the left margin and the strip the collapse control stands in.
const BODY_MARGINS: f32 = 26.0;

/// A text the ribbon painted: its words, where its letters are, and the box it was laid out in, both cut to what is seen.
struct Caption {
    words: String,
    ink: Rect,
    laid: Rect,
}

/// The captions the last frame painted. A caption is set in one of the two ribbon sizes: the glyphs an icon is made of and the samples of a
/// gallery's tiles are not.
fn captions(w: &Window) -> Vec<Caption> {
    fn open(shape: &Shape, clip: Rect, into: &mut Vec<Caption>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, clip, into)),
            Shape::Text(t) => {
                let font = t.galley.job.sections.first().map_or(0.0, |s| s.format.font_id.size);
                if ![size::LABEL, size::GROUP].iter().any(|caption| (font - caption).abs() < 0.005) {
                    return;
                }
                let ink = t.visual_bounding_rect().intersect(clip);
                let laid = t.galley.rect.translate(t.pos.to_vec2()).intersect(clip);
                if ink.is_positive() {
                    into.push(Caption { words: t.galley.text().to_owned(), ink, laid });
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, clipped.clip_rect, &mut found);
    }
    found
}

/// The groups of `tab` as drawn, left to right.
fn groups(w: &Window, tab: &str) -> Vec<Rect> {
    let mut found: Vec<Rect> = elements_named(w, &format!("ribbon.{tab}.group.")).into_iter().map(|(_, r, _)| r).collect();
    found.sort_by(|a, b| a.left().total_cmp(&b.left()));
    found
}

/// The buttons, boxes and folded groups of `tab` as drawn: not the groups, their names, or the parts of a split button or a gallery.
fn controls(w: &Window, tab: &str) -> Vec<Rect> {
    let prefix = format!("ribbon.{tab}.");
    elements_named(w, &prefix)
        .into_iter()
        .filter(|(name, ..)| {
            let rest = &name[prefix.len()..];
            !rest.starts_with("group.") && !rest.starts_with("caption.") && ![".main", ".menu", ".more"].iter().any(|part| rest.ends_with(part))
        })
        .map(|(_, r, _)| r)
        .collect()
}

/// The button, box or folded group a caption stands in; for a group's name, which stands in none, its group.
fn home(caption: &Caption, controls: &[Rect], groups: &[Rect]) -> Option<Rect> {
    let at = caption.ink.center();
    let smallest = |list: &[Rect]| list.iter().filter(|r| r.contains(at)).copied().min_by(|a, b| a.area().total_cmp(&b.area()));
    smallest(controls).or_else(|| smallest(groups))
}

/// What is wrong with the captions of `tab` as the last frame drew them: one that leaves the button or the group it names, or two of different
/// places that cross. (The two lines of one button stand close by design.)
fn faults(w: &Window, tab: &str) -> Vec<String> {
    let groups = groups(w, tab);
    let controls = controls(w, tab);
    let body = groups.iter().fold(Rect::NOTHING, |all, r| all.union(*r));
    let painted: Vec<(Caption, Option<Rect>)> = captions(w)
        .into_iter()
        .filter(|c| body.contains(c.ink.center()))
        .map(|c| {
            let at = home(&c, &controls, &groups);
            (c, at)
        })
        .collect();
    let mut out = Vec::new();
    for (i, (a, home_a)) in painted.iter().enumerate() {
        for (b, home_b) in painted.iter().skip(i + 1) {
            let both = a.ink.intersect(b.ink);
            if home_a != home_b && both.width() > 0.5 && both.height() > 0.5 {
                out.push(format!("{:?} crosses {:?}", a.words, b.words));
            }
        }
        match home_a {
            Some(r) if a.laid.left() >= r.left() - 0.5 && a.laid.right() <= r.right() + 0.5 => {}
            _ => out.push(format!("{:?} leaves its place ({:.1} to {:.1}, place {home_a:?})", a.words, a.laid.left(), a.laid.right())),
        }
    }
    out
}

fn resize(w: &mut Window, width: f32) {
    w.set_size(vec2(width, HEIGHT));
    w.rest();
}

/// The narrowest window in which every group of `tab` is as designed: read from the widths the groups have in a very wide one, and checked.
fn narrowest_full(w: &mut Window, tab: &str) -> f32 {
    resize(w, 3200.0);
    let wide: Vec<f32> = groups(w, tab).iter().map(|r| r.width()).collect();
    assert!(!wide.is_empty(), "the {tab} tab is not drawn");
    // A group takes its width and the point its divider stands on.
    let narrowest = (wide.iter().map(|width| width + 1.0).sum::<f32>() + BODY_MARGINS).ceil();
    let same = |w: &Window| groups(w, tab).iter().map(|r| r.width()).eq(wide.iter().copied());
    resize(w, narrowest);
    assert!(same(w), "{tab} has a group smaller than designed at {narrowest}");
    resize(w, narrowest - 4.0);
    assert!(!same(w), "{tab} keeps every group as designed below {narrowest}: the width is not the narrowest");
    narrowest
}

/// A window with every tab on the row: Developer on, an org chart, swimlanes, a container selected and a ShapeSheet window with the focus.
fn every_tab() -> Window {
    let mut w = drawing_window([1500.0, HEIGHT]);
    run_command(&mut w, "window.developer", json!({"on": true}));
    w.state_mut().execute("shape.drop", &json!({"master": "orgchart.manager", "page": 1, "x": 9.0, "y": 2.0})).unwrap();
    w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1})).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": []}));
    run_command(&mut w, "window.containerAdd", json!({}));
    run_command(&mut w, "window.shapesheet", json!({"of": "page"}));
    let row = tab_names(w.state().tab_context());
    for tab in all_tabs() {
        assert!(row.contains(&tab.label), "{} is not on the row: {row:?}", tab.label);
    }
    w
}

/// The Review tab at 1500 by 900: Comments Pane's caption stays in its button and clear of New Comment's, the other button of its group.
#[test]
fn comments_pane_does_not_run_into_new_comment() {
    let mut w = drawing_window([1500.0, HEIGHT]);
    run_command(&mut w, "window.tab", json!({"tab": "Review"}));
    let button = |name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    let (comments, new) = (button("ribbon.Review.CommentsPaneSplitButton"), button("ribbon.Review.ReviewNewComment"));
    let painted = captions(&w);
    let of = |r: Rect| painted.iter().filter(|c| r.contains(c.ink.center())).collect::<Vec<&Caption>>();
    let (ours, theirs) = (of(comments), of(new));
    let words = |list: &[&Caption]| list.iter().map(|c| c.words.clone()).collect::<Vec<_>>().join(" ");
    assert_eq!(words(&ours), "Comments Pane", "the button names itself");
    assert_eq!(words(&theirs), "New Comment");
    for a in &ours {
        assert!(a.laid.left() >= comments.left() - 0.5 && a.laid.right() <= comments.right() + 0.5, "{:?} {:?} leaves {comments:?}", a.words, a.laid);
        for b in &theirs {
            assert!(!a.ink.intersects(b.ink), "{:?} {:?} crosses {:?} {:?}", a.words, a.ink, b.words, b.ink);
        }
    }
}

/// Every tab, the contextual ones too, at 1500, at the narrowest width that keeps every group as designed, between the two, and at narrower
/// widths that shrink and fold groups.
#[test]
fn no_caption_runs_into_its_neighbours_on_any_tab() {
    let mut w = every_tab();
    let mut faulty = Vec::new();
    for tab in all_tabs() {
        run_command(&mut w, "window.tab", json!({"tab": tab.label}));
        let full = narrowest_full(&mut w, tab.label);
        for width in [1500.0, ((full + 1500.0) / 2.0).round(), full, 1280.0, 1100.0, 900.0, 700.0, 500.0] {
            resize(&mut w, width);
            assert!(!groups(&w, tab.label).is_empty(), "{} is not drawn at {width}", tab.label);
            faulty.extend(faults(&w, tab.label).into_iter().map(|fault| format!("{} at {width} (as designed from {full}): {fault}", tab.label)));
        }
    }
    assert!(faulty.is_empty(), "{}", faulty.join("\n"));
}

#[test]
#[ignore = "writes pictures of the Review and Developer tabs to RIBBON_CAPTIONS_DUMP, for a person to look at"]
fn a_look_at_the_ribbon_captions() {
    let dir = std::path::PathBuf::from(std::env::var_os("RIBBON_CAPTIONS_DUMP").expect("RIBBON_CAPTIONS_DUMP names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w: Window = egui_kittest::Harness::builder()
        .with_size([1500.0, HEIGHT])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| app.with_clock(Clock::manual()));
    w.rest();
    run_command(&mut w, "window.developer", json!({"on": true}));
    for tab in ["Review", "Developer"] {
        run_command(&mut w, "window.tab", json!({"tab": tab}));
        for width in [1500.0, 1100.0] {
            resize(&mut w, width);
            save_png(&dir.join(format!("{tab}-{width}.png")), paint(&w, &textures));
        }
    }
}
