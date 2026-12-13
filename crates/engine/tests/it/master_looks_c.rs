//! The look gaps that the fixes noted and left. Each test drops one master through the public commands, sets what a person would set (a control
//! handle, a size, a Shape Data row) and reads the cells and the `Geometry` the drawing is painted from. Every length is in inches, in the shape's frame; the rules are in `/`
//! (M8 handle places, M18 looks) and the sizes are those of each master's own picture.

use diacraft_doc::{CellAddr, RowKey, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::master_looks_b::{Part, Row, Section, all_sections, at, drop_master, group_cell, parts, read, resize, session, set};
use crate::run;

const EPS: f64 = 1.0e-6;
const MM: f64 = 1.0 / 25.4;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-5
}

/// The shown sections of the shape and of its members.
fn shown(s: &Session, id: u32) -> Vec<Section> {
    all_sections(s, id).into_iter().filter(|g| !g.hidden).collect()
}

/// A `Control` cell of the shape: row `name`, cell `X` or `Y`.
fn control(s: &Session, id: u32, row: &str, name: &str) -> f64 {
    let sheet = SheetRef::Shape(at(s, id));
    read(s, &sheet, &CellAddr::in_row("Control", None, RowKey::name(row), name)).unwrap_or_else(|| panic!("no Controls.{row}.{name}"))
}

// ---- Circle tangents and Arc tangents (blocks 15 and 16) ----------------------------

/// The circles and the straight tangents that show.
fn circles_and_lines(s: &Session, id: u32) -> (usize, usize) {
    let all = shown(s, id);
    let circles = all.iter().filter(|g| g.rows.iter().any(|r| r.kind == "Ellipse")).count();
    let lines = all.iter().filter(|g| g.rows.iter().any(|r| r.kind == "LineTo")).count();
    (circles, lines)
}

#[test]
fn circles_that_lie_one_inside_the_other_have_no_outer_tangent() {
    // What shows while the circles do not hold one another: two whole circles and two tangents, or for Arc tangents one belt of arcs and lines.
    for (master, joined) in [("drawing-tools.circle-tangents", (2, 2)), ("drawing-tools.arc-tangents", (0, 1))] {
        for handle in ["Controls.Row_1.Y", "Controls.Row_2.Y"] {
            let mut s = session();
            let id = drop_master(&mut s, master);
            assert_eq!(circles_and_lines(&s, id), joined, "{master}: on drop, the circles joined by two tangents");
            // The radii differ by 0.95 of the span, less than the span: the circles do not hold one another.
            set(&mut s, id, "Controls.Row_1.Y", "0.25*Width");
            set(&mut s, id, "Controls.Row_2.Y", "0.25*Width");
            set(&mut s, id, handle, "1.2*Width");
            assert_eq!(circles_and_lines(&s, id), joined, "{master} {handle}: nearly inside, still two tangents");
            // The radii differ by more than the span: one circle is inside the other, and no line touches both.
            set(&mut s, id, handle, "1.5*Width");
            assert_eq!(circles_and_lines(&s, id), (2, 0), "{master} {handle}: inside, no tangent");
        }
    }
}

// ---- Side to side 2 (block 14) -------------------------------------------------------------

/// The lowest end of any shown segment: the arriving leg's height after the bend moved down.
fn lowest(s: &Session, id: u32) -> f64 {
    shown(s, id).iter().flat_map(|g| g.rows.iter().map(|r| r.y).collect::<Vec<_>>()).fold(f64::INFINITY, f64::min)
}

#[test]
fn the_bend_handle_of_side_to_side_2_stands_at_half_the_height_with_the_label() {
    let mut s = session();
    let id = drop_master(&mut s, "connectors.side-to-side-2");
    let (width, height) = (group_cell(&s, id, "Width"), group_cell(&s, id, "Height"));
    // M8, observed: handle 1 at (0.5, 0.5) of the box, where M6 puts the label.
    let bend = (control(&s, id, "Bend", "X"), control(&s, id, "Bend", "Y"));
    assert!(close(bend.0, width * 0.5) && close(bend.1, height * 0.5), "Bend {bend:?} in {width} x {height}");
    // The arriving leg is where it was: at the end's height (the lowest point of the link), twice as far as the handle.
    assert!(close(lowest(&s, id), height), "the arriving leg at {}, height {height}", lowest(&s, id));
    run(&mut s, "shape.move_control", json!({ "id": id, "row": "Bend", "dx": 0.0, "dy": -0.4 }));
    assert!(close(lowest(&s, id), height - 0.8), "the arriving leg at {}", lowest(&s, id));
    let (x, y) = (control(&s, id, "Bend", "X"), control(&s, id, "Bend", "Y"));
    assert!(close(y, height * 0.5 - 0.4), "Bend moved to {y}");
    // The label stays on the handle, halfway between the two level legs.
    let pin = (group_cell(&s, id, "TxtPinX"), group_cell(&s, id, "TxtPinY"));
    assert!(close(pin.0, x) && close(pin.1, y), "label {pin:?} against the handle ({x}, {y})");
}

// ---- Drift Knot (block 10) --------------------------------------------------------------

/// The length of the upper join (the upright rule ending on the top edge) and of the left join (the level rule starting on the left edge).
fn joins(s: &Session, id: u32) -> (f64, f64) {
    let height = group_cell(s, id, "Height");
    let mut upper = None;
    let mut left = None;
    for g in shown(s, id) {
        for w in g.rows.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            if b.kind != "LineTo" {
                continue;
            }
            if close(a.x, b.x) && close(a.y.max(b.y), height) {
                upper = Some((a.y - b.y).abs());
            }
            if close(a.y, b.y) && close(a.x.min(b.x), 0.0) {
                left = Some((a.x - b.x).abs());
            }
        }
    }
    (upper.expect("an upper join"), left.expect("a left join"))
}

#[test]
fn both_joins_of_drift_knot_stay_short_as_the_corner_gets_smaller() {
    let mut s = session();
    let id = drop_master(&mut s, "embellishments.drift-knot");
    let (upper, left) = joins(&s, id);
    assert!(upper > 0.0 && left > 0.0);
    for (corner, share) in [("Width*0.25", 0.5), ("Width*0.05", 0.1)] {
        set(&mut s, id, "Controls.Corner", corner);
        let now = joins(&s, id);
        assert!(close(now.0, upper * share) && close(now.1, left * share), "{corner}: joins {now:?}, on drop ({upper}, {left})");
        // The turn stays inside the box.
        let (width, height) = (group_cell(&s, id, "Width"), group_cell(&s, id, "Height"));
        for g in shown(&s, id) {
            let (x0, y0, x1, y1) = g.bounds();
            assert!(x0 > -EPS && y0 > -EPS && x1 < width + EPS && y1 < height + EPS, "{corner}: {x0} {y0} {x1} {y1}");
        }
    }
}

// ---- Raised shadows (S-R7) -------------------------------------------------------------

/// The shadow offset of the shape as it falls on the page: its own offset, flipped and turned with the shape.
fn shadow_on_page(s: &Session, id: u32) -> (f64, f64) {
    let sheet = SheetRef::Shape(at(s, id));
    let flip = |name: &str| if read(s, &sheet, &CellAddr::direct(name)).unwrap_or(0.0) != 0.0 { -1.0 } else { 1.0 };
    let local = (group_cell(s, id, "User.ShadowX") * flip("FlipX"), group_cell(s, id, "User.ShadowY") * flip("FlipY"));
    let angle = read(s, &sheet, &CellAddr::direct("Angle")).unwrap_or(0.0);
    (local.0 * angle.cos() - local.1 * angle.sin(), local.0 * angle.sin() + local.1 * angle.cos())
}

#[test]
fn raised_shadows_fall_the_same_way_on_the_page_however_the_shape_is_turned() {
    let depth = |s: &Session, id: u32| 0.1 * group_cell(s, id, "Width").min(group_cell(s, id, "Height"));
    let mut wrong = Vec::new();
    for master in [
        "blocks-raised.square-block",
        "blocks-raised.horizontal-bar",
        "blocks-raised.vertical-bar",
        "blocks-raised.up-arrow",
        "blocks-raised.down-arrow",
        "blocks-raised.up-down-arrow",
        "blocks-raised.up-arrow-open",
        "blocks-raised.down-arrow-open",
        "blocks-raised.elbow-2",
    ] {
        for turn in [None, Some(("Angle", "30 deg")), Some(("FlipX", "1")), Some(("FlipY", "1"))] {
            let mut s = session();
            let id = drop_master(&mut s, master);
            if let Some((name, value)) = turn {
                set(&mut s, id, name, value);
            }
            // Down and to the right by a tenth of the smaller side, as on an unturned block.
            let (page, d) = (shadow_on_page(&s, id), depth(&s, id));
            if !(close(page.0, d) && close(page.1, -d)) {
                wrong.push(format!("{master} {turn:?}: {page:?} against ({d}, {})", -d));
            }
            // Manual Shadow starts where Automatic stood: choosing it moves nothing.
            run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "User.AutoShadow", "formula": "FALSE" }));
            let manual = shadow_on_page(&s, id);
            if !(close(manual.0, page.0) && close(manual.1, page.1)) {
                wrong.push(format!("{master} {turn:?}: manual {manual:?} against {page:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

// ---- Glyph corners (network and computer pictograms) ---------------------------------------------------------------------------

/// The quarter arcs of the sections: an arc whose ends differ in both directions and whose through point is at the corner's 45 degrees.
fn quarters(sections: &[Section]) -> Vec<(Row, Row)> {
    let mut out = Vec::new();
    for g in sections {
        for w in g.rows.windows(2) {
            let (from, to) = (&w[0], &w[1]);
            if to.kind == "EllipticalArcTo" && !close(from.x, to.x) && !close(from.y, to.y) {
                out.push((from.clone(), to.clone()));
            }
        }
    }
    out
}

#[test]
fn the_rounded_corners_of_the_tablet_and_phone_glyphs_stay_on_their_ellipses_after_a_resize() {
    for master in ["computers.tablet-device", "computers-3d.tablet-computer", "network.smart-phone", "network-3d.smart-phone"] {
        for (w, h) in [(3.0, 0.8), (0.8, 2.4)] {
            let mut s = session();
            let id = drop_master(&mut s, master);
            resize(&mut s, id, w, h);
            let arcs = quarters(&all_sections(&s, id));
            assert!(arcs.len() >= 4, "{master}: {} quarter arcs", arcs.len());
            for (from, to) in arcs {
                let (rx, ry) = ((to.x - from.x).abs(), (to.y - from.y).abs());
                assert!((to.d - rx / ry).abs() < 1.0e-3 * (rx / ry), "{master} {w} x {h}: ratio {} for a corner of {rx} by {ry}", to.d);
            }
        }
    }
}

// ---- Audio Player (M18) ----------------------------

/// The member of the player's bar that draws line strokes only between the track and the volume mark.
fn time_of(members: &[Part]) -> Option<&Part> {
    let track_end = members.iter().filter(|p| close(p.height, 0.8 * MM)).flat_map(|p| p.sections.iter().map(|g| g.bounds().2)).fold(0.0, f64::max);
    members.iter().find(|p| {
        !p.sections.is_empty()
            && p.sections.iter().all(|g| g.no_fill && g.rows.iter().all(|r| r.kind == "MoveTo" || r.kind == "LineTo"))
            && p.sections.iter().all(|g| g.bounds().0 > track_end)
    })
}

#[test]
fn an_audio_player_draws_its_time_between_the_track_and_the_volume_mark() {
    for master in ["wireframe-web-media.audio-player", "wireframe-mobile-media.audio-player"] {
        for wide in [None, Some(6.0)] {
            let mut s = session();
            let id = drop_master(&mut s, master);
            if let Some(w) = wide {
                let height = group_cell(&s, id, "Height");
                resize(&mut s, id, w, height);
            }
            let members = parts(&s, id);
            let width = group_cell(&s, id, "Width");
            let time = time_of(&members).unwrap_or_else(|| panic!("{master}: no time"));
            // Several strokes (a number with a colon), inside the bar, short of the volume mark at 6 mm from the end.
            assert!(time.sections.iter().flat_map(|g| &g.rows).filter(|r| r.kind == "LineTo").count() >= 8, "{master}: {:?}", time.sections);
            let right = time.sections.iter().map(|g| g.bounds().2).fold(0.0, f64::max);
            assert!(right < width - 6.0 * MM + EPS, "{master}: the time ends at {right} of {width}");
            // Drawn, not typed: the time is no text (M4: no member holds text on drop).
            assert!(time.text.is_empty(), "{master}: the time holds text {:?}", time.text);
        }
    }
}

// ---- Circular arrows (M18) -----------------------------------------------

/// The places of one arrow's outline as `(angle, share of the half box)`.
fn polar(width: f64, height: f64, g: &Section) -> Vec<(f64, f64)> {
    g.points()
        .into_iter()
        .map(|(x, y)| {
            let (u, v) = ((x / width - 0.5) * 2.0, (y / height - 0.5) * 2.0);
            (v.atan2(u).to_degrees(), u.hypot(v))
        })
        .collect()
}

#[test]
fn circular_arrows_end_in_arrowheads_that_chase_each_other() {
    for count in [3_u32, 4, 5] {
        let mut s = session();
        let id = drop_master(&mut s, "marketing.circular-arrows");
        run(&mut s, "shapedata.set", json!({ "id": id, "row": "subtype", "value": count.to_string() }));
        let (width, height) = (group_cell(&s, id, "Width"), group_cell(&s, id, "Height"));
        let arrows: Vec<Section> = parts(&s, id).into_iter().flat_map(|p| p.sections).filter(|g| !g.hidden && g.has_arc()).collect();
        assert_eq!(arrows.len(), count as usize, "{count} arrows");
        for arrow in &arrows {
            let places = polar(width, height, arrow);
            // The head: a tip on the band's middle between a point beyond the outer edge and a point inside the inner one.
            let tip = places
                .windows(3)
                .find(|w| (w[0].1 - 1.0).abs() < 1.0e-3 && (w[1].1 - 0.725).abs() < 1.0e-3 && (w[2].1 - 0.45).abs() < 1.0e-3)
                .map(|w| (w[0].0, w[1].0))
                .unwrap_or_else(|| panic!("{count}: no arrowhead in {places:?}"));
            // Every head points clockwise: its tip is turned that way from its base.
            let turn = (tip.1 - tip.0 + 540.0).rem_euclid(360.0) - 180.0;
            assert!(turn < -5.0 && turn > -30.0, "{count}: the head turns {turn} degrees from base to tip");
        }
    }
}
