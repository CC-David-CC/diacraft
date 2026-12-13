//! The one-dimensional masters of the Business Process stencils: their looks (the line ends, pattern and weight of M13) and the figures drawn along their own line, x along it as a share of its
//! length and y across it (the line itself is at half the master's height, which is 0 for a plain line). DiaCraft's own drawings from each master's look words (M18).

use crate::stencil::{ConnectorLook, Flag, LineEnd, PathSpec, Route, Seg, fh, fk, fw};

/// The look of a figure drawn along its line: its ends, pattern and weight (M13). The custom pattern of the reference's striped push arrow (254) is drawn by the figure, so the line is solid
/// and thin.
pub(super) const fn look(begin: u8, end: u8, pattern: u8, weight_pt: f64) -> ConnectorLook {
    // The reference paints that arrow with a 10 pt line of its pattern; here the figure is the band, drawn in a plain line.
    let (pattern, weight_pt) = if pattern == 254 { (1, 0.75) } else { (pattern, weight_pt) };
    ConnectorLook {
        begin: if begin == 0 { LineEnd::None } else { LineEnd::Number(begin) },
        end: if end == 0 { LineEnd::None } else { LineEnd::Number(end) },
        pattern,
        guard_pattern: false,
        route: Route::Page,
        weight_pt: Some(weight_pt),
        compound: None,
    }
}

/// The look of a routed connector: DiaCraft's dynamic connector with the stencil's ends and weight (M13), in the page's route or right-angled.
pub(super) const fn routed(begin: u8, end: u8, weight_pt: f64, right_angle: bool) -> ConnectorLook {
    ConnectorLook { route: if right_angle { Route::RightAngle } else { Route::Page }, ..look(begin, end, 1, weight_pt) }
}

const fn open(segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill: false, segs, no_show: Flag::Off, no_line: Flag::Off }
}

const fn to(x: f64, y: f64) -> Seg {
    Seg::Move(fw(x), fh(y))
}

const fn on(x: f64, y: f64) -> Seg {
    Seg::Line(fw(x), fh(y))
}

/// A straight line from end to end.
pub(super) static STRAIGHT: [PathSpec; 1] = [open(&[to(0.0, 0.5), on(1.0, 0.5)])];

/// A line with a small open bracket at its end, where the reference text sits.
pub(super) static REFERENCE: [PathSpec; 2] = [open(&[to(0.0, 0.5), on(1.0, 0.5)]), open(&[to(0.94, 0.2), on(1.0, 0.2), on(1.0, 0.8), on(0.94, 0.8)])];

/// A line that runs straight and then bends in an arc.
pub(super) static LINE_CURVE: [PathSpec; 1] =
    [open(&[to(0.0, 0.5), on(0.5, 0.5), Seg::Arc { to: (fw(1.0), fh(0.5)), via: (fw(0.75), fh(0.5).plus(fw(0.15))) }])];

/// A level line with a small return hook on it.
pub(super) static BRANCH_RETURN: [PathSpec; 2] =
    [open(&[to(0.0, 0.5), on(1.0, 0.5)]), open(&[to(0.38, 0.5), on(0.38, 0.9), on(0.46, 0.9), on(0.46, 0.7)])];
/// A level line with a small branch mark that has no return hook.
pub(super) static BRANCH_NO_RETURN: [PathSpec; 2] = [open(&[to(0.0, 0.5), on(1.0, 0.5)]), open(&[to(0.4, 0.5), on(0.4, 0.9), on(0.48, 0.9)])];
/// A level line broken by a small zig-zag.
pub(super) static INTERRUPT: [PathSpec; 2] =
    [open(&[to(0.0, 0.5), on(0.36, 0.5), to(0.44, 0.5), on(1.0, 0.5)]), open(&[to(0.36, 0.5), on(0.39, 1.0), on(0.41, 0.0), on(0.44, 0.5)])];
/// A level line with a small square control mark on it.
pub(super) static EXTERNAL_CONTROL: [PathSpec; 2] =
    [open(&[to(0.0, 0.5), on(1.0, 0.5)]), open(&[to(0.37, 0.2), on(0.43, 0.2), on(0.43, 0.8), on(0.37, 0.8), on(0.37, 0.2)])];
/// A level line with a small double bar on it.
pub(super) static REFINEMENT: [PathSpec; 2] =
    [open(&[to(0.0, 0.5), on(1.0, 0.5)]), open(&[to(0.42, 0.1), on(0.42, 0.9), to(0.46, 0.1), on(0.46, 0.9)])];

/// A broad arrow of a fixed width drawn as a band of stripes (the push arrow): its outline and the stripes across it.
pub(super) static STRIPED_ARROW: [PathSpec; 2] = [
    open(&[
        Seg::Move(fw(0.0), fk(-0.08)),
        Seg::Line(fw(0.8), fk(-0.08)),
        Seg::Line(fw(0.8), fk(-0.16)),
        Seg::Line(fw(1.0), fk(0.0)),
        Seg::Line(fw(0.8), fk(0.16)),
        Seg::Line(fw(0.8), fk(0.08)),
        Seg::Line(fw(0.0), fk(0.08)),
        Seg::Line(fw(0.0), fk(-0.08)),
    ]),
    open(&[
        Seg::Move(fw(0.1), fk(-0.08)),
        Seg::Line(fw(0.15), fk(0.08)),
        Seg::Move(fw(0.25), fk(-0.08)),
        Seg::Line(fw(0.3), fk(0.08)),
        Seg::Move(fw(0.4), fk(-0.08)),
        Seg::Line(fw(0.45), fk(0.08)),
        Seg::Move(fw(0.55), fk(-0.08)),
        Seg::Line(fw(0.6), fk(0.08)),
        Seg::Move(fw(0.7), fk(-0.08)),
        Seg::Line(fw(0.75), fk(0.08)),
    ]),
];

/// A wide hollow arrow with a broad head (the shipment arrow), as tall as the master.
pub(super) static HOLLOW_ARROW: [PathSpec; 1] =
    [open(&[to(0.0, 0.3), on(0.7, 0.3), on(0.7, 0.05), on(1.0, 0.5), on(0.7, 0.95), on(0.7, 0.7), on(0.0, 0.7), on(0.0, 0.3)])];

/// Two parallel level lines with the letters F I F O between them.
pub(super) static FIFO: [PathSpec; 2] = [
    open(&[to(0.0, 0.0), on(1.0, 0.0), to(0.0, 1.0), on(1.0, 1.0)]),
    open(&[
        to(0.38, 0.2),
        on(0.38, 0.8),
        on(0.44, 0.8),
        to(0.38, 0.5),
        on(0.43, 0.5),
        to(0.48, 0.2),
        on(0.48, 0.8),
        to(0.52, 0.2),
        on(0.52, 0.8),
        on(0.58, 0.8),
        to(0.52, 0.5),
        on(0.57, 0.5),
        to(0.62, 0.2),
        on(0.66, 0.2),
        on(0.66, 0.8),
        on(0.62, 0.8),
        on(0.62, 0.2),
    ]),
];

/// An arrow bowing upward.
pub(super) static BOW: [PathSpec; 1] = [open(&[to(0.0, 0.5), Seg::Arc { to: (fw(1.0), fh(0.5)), via: (fw(0.5), fh(0.5).plus(fw(0.2))) }])];
/// A line with one right-angle corner, in the box of the run of its ends: across to above or below its end, then straight to it.
pub(super) static CORNER: [PathSpec; 1] = [open(&[to(0.0, 0.0), on(1.0, 0.0), on(1.0, 1.0)])];
/// A line that bends twice to turn back on itself, in the box of the run of its ends: 25 mm below them (M8's handle distance) and across.
pub(super) static TURN_BACK: [PathSpec; 1] = [open(&[to(0.0, 0.0), Seg::Line(fw(0.0), fk(-0.9843)), Seg::Line(fw(1.0), fk(-0.9843)), on(1.0, 1.0)])];
/// A zig-zag line (electronic information).
pub(super) static ZIGZAG: [PathSpec; 1] = [open(&[to(0.0, 0.5), on(0.4, 0.5), on(0.5, 1.0), on(0.5, 0.0), on(0.6, 0.5), on(1.0, 0.5)])];
