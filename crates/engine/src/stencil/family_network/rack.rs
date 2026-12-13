//! **The rack**: the Rack and the Cabinet, two-dimensional frames
//! with one connection point at each rack unit of each rail, and fifteen pieces of 19-inch equipment, one-dimensional shapes whose ends are the lower corners of their front panel, so that
//! dropping the ends on two facing points of the rails seats them. The masters are drawn at 1:20 (MAPSCALE's `rack-equipment` row), but the two dimension lines at 1:1: every length here is a drawing length.
//!
//! * Our rule: a frame is `BaseHeight + UCount * OneUHeight + TopHeight` high and a piece of equipment `UCount * OneUHeight` (its height locked: the
//!   count sets it, and a drop scale keeps the formula), read from the Shape Data's
//!   `UCount` and the `User` rows; `Height` in the Shape Data is the real height those give (44.45 mm a unit). The rows are lengths of the master's drawing times the drop factor
//!   So a drop beyond the range of eight keeps the size on paper, as the blank-page pass read it (a one-unit server 24.13 x 2.2225 mm).
//! * Our rule, provisional, from and each master's M10: a master drops with the unit count its spec measured **on a page within the range of eight of its 1:20** (the Rack
//!   Diagram's 1:20 and 1:12 pages: Rack and Cabinet 42 U, Server and Router 2 8 U, ...) and with the count the blank-page pass read **beyond it** (an unscaled page: Rack 1 U). Pages
//!   between were not measured. The count is the Shape Data's own after the drop: a person's number replaces it; how a changed count reshapes the frame was not observed.
//! * Our rule, and M7: the frame's 102 points are 51 levels of two, one on each rail, at the base and at the top of each unit; the levels past the frame's count stand
//!   at its top, as the 1 U frame shows them (M7: four places in all).
//! * Our rule: Hide U sizes turns `User.ShowU` over (one undo step) and hides the unit scale: the rack's ticks at each unit and a piece's ticks at its units.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use super::super::family_general::figure::{E, Facts, Path, Pen, h, w};
use super::put;
use crate::stencil::meta::Units;
use crate::stencil::{MasterSpec, number_text};

/// One rack unit, 1.75 inches (44.45 mm).
const U_IN: f64 = 1.75;
/// The levels of rail points: 51 levels of two make the 102 points (M7).
const LEVELS: usize = 51;

/// The unit counts of each master: on a blank page (its M10) and on the Rack Diagram's pages.
const fn counts(local: &str) -> Option<(u8, u8)> {
    Some(match local.as_bytes() {
        b"rack" | b"cabinet" => (1, 42),
        b"server" => (1, 8),
        b"router-2" => (5, 8),
        b"cable-tray-spacer" => (1, 5),
        b"router-1" => (2, 4),
        b"raid-array" => (3, 3),
        b"patch-panel" => (2, 2),
        b"switch" | b"standalone-file-storage" | b"tape-drive" | b"lcd-monitor" | b"bridge" | b"power-supply-ups" => (1, 2),
        b"power-strip" | b"keyboard-tray" | b"shelf" => (1, 1),
        _ => return None,
    })
}

/// Whether the master is a frame: the Rack or the Cabinet.
fn is_frame(local: &str) -> bool {
    matches!(local, "rack" | "cabinet")
}

/// Whether the master is one of the two dimension lines.
fn is_dimension(local: &str) -> bool {
    local.starts_with("dimensioning-")
}

/// The frame's base and top in drawing inches (M12: 3.75 mm and 2 mm at 1:20 on paper; the US file's split of its 4.5 inches is not known, and is taken in the metric
/// proportion, provisionally).
fn base_and_top(units: Units) -> (f64, f64) {
    match units {
        Units::Metric => (75.0 / 25.4, 40.0 / 25.4),
        Units::Us => (4.5 * 75.0 / 115.0, 4.5 * 40.0 / 115.0),
    }
}

/// The width between the rails' holes, 19 inches (482.6 mm, RE M12 `HoleWidthSpacing`).
const HOLES_IN: f64 = 19.0;

fn f(text: impl Into<String>) -> E {
    E::F(text.into())
}

/// Draws a master of Rack-mounted Equipment, in its drawing units: the frames with their rails and unit scale, the equipment's front panels, the dimension lines.
pub(super) fn draw(spec: &MasterSpec, local: &str, _units: Units, p: &mut Pen) {
    let _ = spec;
    if is_frame(local) {
        frame(local == "cabinet", p);
        return;
    }
    if is_dimension(local) {
        dimension(p);
        return;
    }
    panel(local, p);
}

/// The left and right of the rails' holes, as formulas.
const LEFT: &str = "(Width-User.HoleWidthSpacing)*0.5";
const RIGHT: &str = "(Width+User.HoleWidthSpacing)*0.5";

/// A rack (or a cabinet with its side panels): the base, the top, two rails, the unit scale (ticks at each unit on the left rail) and the 102 rail points.
fn frame(cabinet: bool, p: &mut Pen) {
    let top = "Height-User.TopHeight";
    if cabinet {
        // The side panels stand between the base and the top: a shape's fills are one even-odd path, so a part lying on another would cut a hole at each corner.
        let panel =
            |x0: E, x1: E| Path::polygon(vec![(x0.clone(), f("User.BaseHeight")), (x1.clone(), f("User.BaseHeight")), (x1, f(top)), (x0, f(top))]);
        p.path(panel(w(0.0), f("User.PanelThickness")));
        p.path(panel(f("Width-User.PanelThickness"), w(1.0)));
    }
    p.path(Path::polygon(vec![(w(0.0), h(0.0)), (w(1.0), h(0.0)), (w(1.0), f("User.BaseHeight")), (w(0.0), f("User.BaseHeight"))]));
    p.path(Path::polygon(vec![(w(0.0), f(top)), (w(1.0), f(top)), (w(1.0), h(1.0)), (w(0.0), h(1.0))]));
    let rail = "User.OneUHeight*0.4";
    p.path(Path::polygon(vec![
        (f(format!("{LEFT}-{rail}")), f("User.BaseHeight")),
        (f(LEFT), f("User.BaseHeight")),
        (f(LEFT), f(top)),
        (f(format!("{LEFT}-{rail}")), f(top)),
    ]));
    p.path(Path::polygon(vec![
        (f(RIGHT), f("User.BaseHeight")),
        (f(format!("{RIGHT}+{rail}")), f("User.BaseHeight")),
        (f(format!("{RIGHT}+{rail}")), f(top)),
        (f(RIGHT), f(top)),
    ]));
    // The unit scale: a tick at the top of each unit, on the left rail.
    let mut ticks = Vec::with_capacity(LEVELS * 2);
    for k in 1..LEVELS {
        let y = format!("User.BaseHeight+MIN({k},Prop.UCount)*User.OneUHeight");
        ticks.push(super::super::family_general::figure::Seg::Move(f(format!("{LEFT}-{rail}*2")), f(y.clone())));
        ticks.push(super::super::family_general::figure::Seg::Line(f(LEFT), f(y)));
    }
    p.path(Path { segs: ticks, fill: false, stroke: true, hidden: Some("NOT(User.ShowU)".to_owned()) });
    for level in 0..LEVELS {
        let y = format!("User.BaseHeight+MIN({level},Prop.UCount)*User.OneUHeight");
        p.point_at(level * 2, f(LEFT), f(y.clone()));
        p.point_at(level * 2 + 1, f(RIGHT), f(y));
    }
    p.handle_at(0, w(1.1), h(1.0));
}

/// A front panel: the body, the details of the piece, and the ticks of its units at its left edge.
fn panel(local: &str, p: &mut Pen) {
    p.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]));
    let mut details: Vec<Path> = Vec::new();
    let boxes = |cols: usize, rows: usize, x0: f64, x1: f64, y0: f64, y1: f64| -> Path {
        let mut segs = Vec::new();
        let (cw, rh) = ((x1 - x0) / cols as f64, (y1 - y0) / rows as f64);
        for c in 0..cols {
            for r in 0..rows {
                let (a, b) = (x0 + cw * c as f64 + cw * 0.1, y0 + rh * r as f64 + rh * 0.2);
                let (c2, d) = (a + cw * 0.8, b + rh * 0.6);
                segs.extend([
                    super::super::family_general::figure::Seg::Move(w(a), h(b)),
                    super::super::family_general::figure::Seg::Line(w(c2), h(b)),
                    super::super::family_general::figure::Seg::Line(w(c2), h(d)),
                    super::super::family_general::figure::Seg::Line(w(a), h(d)),
                    super::super::family_general::figure::Seg::Line(w(a), h(b)),
                ]);
            }
        }
        Path { segs, fill: false, stroke: true, hidden: None }
    };
    match local {
        "server" => details.push(boxes(4, 1, 0.06, 0.5, 0.15, 0.85)),
        "lcd-monitor" => details.push(boxes(1, 1, 0.2, 0.8, 0.3, 0.7)),
        "keyboard-tray" => details.push(boxes(12, 2, 0.15, 0.85, 0.15, 0.85)),
        "raid-array" => details.push(boxes(6, 3, 0.06, 0.94, 0.08, 0.92)),
        "standalone-file-storage" => details.push(boxes(4, 1, 0.1, 0.9, 0.2, 0.8)),
        "tape-drive" => details.push(boxes(1, 1, 0.35, 0.65, 0.35, 0.65)),
        "router-1" => details.push(boxes(8, 2, 0.08, 0.7, 0.2, 0.8)),
        "router-2" => details.push(boxes(2, 4, 0.08, 0.92, 0.08, 0.92)),
        "switch" => details.push(boxes(16, 2, 0.06, 0.94, 0.15, 0.85)),
        "bridge" => {
            details.push(boxes(4, 1, 0.06, 0.4, 0.25, 0.75));
            details.push(boxes(4, 1, 0.6, 0.94, 0.25, 0.75));
        }
        "patch-panel" => details.push(boxes(12, 2, 0.06, 0.94, 0.15, 0.85)),
        "power-supply-ups" => details.push(boxes(5, 1, 0.5, 0.94, 0.3, 0.7)),
        "power-strip" => details.push(boxes(8, 1, 0.1, 0.9, 0.2, 0.8)),
        "cable-tray-spacer" => details.push(boxes(1, 1, 0.3, 0.7, 0.3, 0.7)),
        _ => {}
    }
    for d in details {
        p.path(d);
    }
    // The unit scale of the piece: a tick at the top of each of its units but the last, at its left edge.
    let mut ticks = Vec::new();
    for k in 1..LEVELS {
        let y = format!("MIN({k},Prop.UCount)*User.OneUHeight");
        ticks.push(super::super::family_general::figure::Seg::Move(w(0.0), f(y.clone())));
        ticks.push(super::super::family_general::figure::Seg::Line(w(0.03), f(y)));
    }
    p.path(Path { segs: ticks, fill: false, stroke: true, hidden: Some("NOT(User.ShowU)".to_owned()) });
    p.handle_at(0, w(1.05), h(0.5));
}

/// A dimension line: the line with its arrowheads and its extension lines, the line along the middle of the frame.
fn dimension(p: &mut Pen) {
    let arrow = 0.04;
    p.path(Path::from(w(0.0), h(0.5)).line(w(1.0), h(0.5)).open());
    p.path(Path::polygon(vec![(w(0.0), h(0.5)), (w(arrow), h(0.62)), (w(arrow), h(0.38))]));
    p.path(Path::polygon(vec![(w(1.0), h(0.5)), (w(1.0 - arrow), h(0.62)), (w(1.0 - arrow), h(0.38))]));
    // The extension lines; what the Extension Lines list does to them was not seen (the menu's item is greyed), so both stand.
    p.path(Path::from(w(0.0), h(0.0)).line(w(0.0), h(1.0)).open());
    p.path(Path::from(w(1.0), h(0.0)).line(w(1.0), h(1.0)).open());
}

/// A length of the master's drawing, `inches`, times the drop factor, in the cell's unit `unit`.
fn scaled(inches: f64, unit: &str) -> Cell {
    Cell::with_formula(
        &format!("{}*{}", number_text(inches), crate::stencil::group_master::drop_factor(crate::stencil::group_master::Factor::Shape)),
        None,
    )
    .with_unit(unit)
}

/// The one-dimensional frame of a piece of equipment or a dimension line: its ends the master's length apart along its angle, its height the units' or the dimension
/// line's, the pin on the line and, for equipment, the panel above it (`LocPinY` 0: the ends are the panel's lower corners).
pub(super) fn finish(spec: &MasterSpec, facts: &Facts, units: Units, shape: &mut Shape) {
    let local = spec.id.split_once('.').map_or(spec.id, |(_, l)| l);
    let sheet = Arc::make_mut(&mut shape.sheet);
    if is_frame(local) {
        put(
            sheet,
            &CellAddr::direct("Height"),
            Cell::with_formula("User.BaseHeight+Prop.UCount*User.OneUHeight+User.TopHeight", None).with_unit(unit(units)),
        );
        // The height is the units': a drag keeps it and the Shape Data changes it.
        put(sheet, &CellAddr::direct("LockHeight"), Cell::constant(Value::from_text("1")));
        return;
    }
    let (length, _) = spec.size_in(units);
    let vertical = facts.vector_mm.is_some_and(|(vx, vy)| vx == 0.0 && vy != 0.0);
    let (end_x, end_y) = if vertical { (0.0, length) } else { (length, 0.0) };
    let exact = |n: f64| Cell::constant(Value::from_number(n).unwrap_or_else(|| Value::from_text("0"))).with_unit("IN");
    for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", end_x), ("EndY", end_y)] {
        put(sheet, &CellAddr::direct(name), exact(value));
    }
    let height = if is_dimension(local) {
        // The dimension line's frame: its 7 mm (its M5) as a drawing length of its own scale, times the drop factor.
        let paper = facts.metric_mm.1 / 25.4;
        format!(
            "{}*{}",
            number_text(spec.master_scale(units).drawing_of(paper)),
            crate::stencil::group_master::drop_factor(crate::stencil::group_master::Factor::Shape)
        )
    } else {
        "Prop.UCount*User.OneUHeight".to_owned()
    };
    let loc_pin_y = if is_dimension(local) { "Height*0.5" } else { "0" };
    for (name, formula) in [
        ("PinX", "GUARD((BeginX+EndX)/2)"),
        ("PinY", "GUARD((BeginY+EndY)/2)"),
        ("Width", "GUARD(SQRT((EndX-BeginX)^2+(EndY-BeginY)^2))"),
        ("Height", height.as_str()),
        ("LocPinX", "Width*0.5"),
        ("LocPinY", loc_pin_y),
    ] {
        put(sheet, &CellAddr::direct(name), Cell::with_formula(formula, None).with_unit(unit(units)));
    }
    put(sheet, &CellAddr::direct("Angle"), Cell::with_formula("GUARD(ATAN2(EndY-BeginY,EndX-BeginX))", None));
    if !is_dimension(local) {
        put(sheet, &CellAddr::direct("LockHeight"), Cell::constant(Value::from_text("1")));
    }
}

fn unit(units: Units) -> &'static str {
    match units {
        Units::Metric => "MM",
        Units::Us => "IN",
    }
}

/// The rows of the rack's scale: the unit count, the real height, the `User` lengths of the master's drawing, and the US hole spacing.
pub(super) fn rows(spec: &MasterSpec, units: Units, sheet: &mut Sheet) {
    let local = spec.id.split_once('.').map_or(spec.id, |(_, l)| l);
    let unit_name = unit(units);
    let one_u = match units {
        Units::Metric => 44.45 / 25.4,
        Units::Us => U_IN,
    };
    if let Some((blank, template)) = counts(local) {
        let at = |cell: &str| CellAddr::in_row("Property", None, RowKey::name("UCount"), cell);
        // A drop beyond the range of eight writes its ratio; a drop within it writes none, and the cell reads the root style's 1 (or 0 where it has none).
        put(sheet, &at("Value"), Cell::with_formula(&format!("IF(AND(DropOnPageScale>0,ABS(DropOnPageScale-1)>0.000001),{blank},{template})"), None));
        put(sheet, &CellAddr::in_row("User", None, RowKey::name("OneUHeight"), "Value"), scaled(one_u, unit_name));
        let real = if is_frame(local) {
            let (base, top) = base_and_top(units);
            format!("{}+Prop.UCount*{}", number_text(base + top), number_text(one_u))
        } else {
            format!("Prop.UCount*{}", number_text(one_u))
        };
        put(sheet, &CellAddr::in_row("Property", None, RowKey::name("Height"), "Value"), Cell::with_formula(&real, None).with_unit(unit_name));
        put(sheet, &CellAddr::in_row("User", None, RowKey::name("ShowU"), "Value"), Cell::with_formula("TRUE", None).with_unit("BOOL"));
    }
    if is_frame(local) {
        let (base, top) = base_and_top(units);
        for (name, inches) in [("BaseHeight", base), ("TopHeight", top), ("HoleWidthSpacing", HOLES_IN), ("PanelThickness", 25.0 / 25.4)] {
            if name == "PanelThickness" && local != "cabinet" {
                continue;
            }
            put(sheet, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), scaled(inches, unit_name));
        }
        if units == Units::Us {
            // The US page reads the spacing in inches (19 in on the US page); the list is the metric one's in inches, provisionally.
            let at = |cell: &str| CellAddr::in_row("Property", None, RowKey::name("HoleSpacing"), cell);
            put(sheet, &at("Format"), Cell::constant(Value::from_text("19 in;21 in;23 in;25 in")).with_unit("STR"));
            put(sheet, &at("Value"), Cell::constant(Value::from_text("19 in")).with_unit("STR"));
        }
    }
}
