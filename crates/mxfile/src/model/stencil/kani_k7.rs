//! Kani proofs of group K7 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The rows a stencil's figure makes, as the reader counts them before it makes them:
//! - **`Figure::rows`** of a path is one row for each command and [`ARC_ROWS`] for each `arc`, the count `write_stencil`'s own harness holds its writer's `rows` to (the
//!   writer's segments and these commands are the same six kinds), so the writer and the reader count the same rows for the same commands; a rectangle is five rows, a
//!   rounded one nine and an ellipse one.
//! - **`Figure::least_rows`**, the rows charged to the model's budget before they are made (`outline`), is never more than `rows`, the cap the drawing is held to.
//!
//! Paths of up to four commands, every kind of each free, every point one of two fixed points, so that whether an `arc` ends where the pen is, the one comparison of
//! points `least_rows` makes, is free too.

use super::{ARC_ROWS, Command, Figure, P};

/// The two points a command may go to: whether an `arc` goes to where the pen is depends on which of them its end and the pen's are.
const POINTS: [P; 2] = [(0.0, 0.0), (3.0, 4.0)];

/// The most commands of a path.
const MOST: usize = 4;

/// One of the two points.
fn any_point() -> P {
    if kani::any() { POINTS[0] } else { POINTS[1] }
}

/// A command of any kind, by its number (the order of [`Command`]'s kinds, the writer's harness uses the same): 0 `Move`, 1 `Line`, 2 `Quad`, 3 `Curve`, 4 `Arc`, 5
/// `Close`. Control points are fixed: no count looks at them.
fn command(kind: u8) -> Command {
    let to = any_point();
    let control = (1.0, 1.0);
    match kind {
        0 => Command::Move(to),
        1 => Command::Line(to),
        2 => Command::Quad(control, to),
        3 => Command::Curve(control, control, to),
        4 => Command::Arc { rx: 2.0, ry: 1.0, rotation: 0.0, large: false, sweep: true, to },
        _ => Command::Close,
    }
}

/// A path of up to [`MOST`] commands of free kinds, and the number of its arcs.
fn any_path() -> (Vec<Command>, usize) {
    let n: usize = kani::any();
    kani::assume(n <= MOST);
    let mut commands = Vec::with_capacity(MOST);
    let mut arcs = 0usize;
    for _ in 0..n {
        let kind: u8 = kani::any();
        kani::assume(kind < 6);
        if kind == 4 {
            arcs += 1;
        }
        commands.push(command(kind));
    }
    (commands, arcs)
}

/// `rows` of every path of up to four commands is one row for each command and [`ARC_ROWS`] for each `arc`; a rectangle is five, a rounded one nine and an ellipse one.
#[kani::proof]
#[kani::unwind(6)]
fn the_rows_of_a_figure_are_one_a_command_and_an_arcs_four() {
    let (commands, arcs) = any_path();
    let n = commands.len();
    let rows = Figure::Path(commands).rows();
    assert!(rows == n + arcs * (ARC_ROWS as usize - 1));
    assert!(Figure::Rect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }.rows() == 5);
    assert!(Figure::Round { x: 0.0, y: 0.0, w: 1.0, h: 1.0, share: 0.15 }.rows() == 9);
    assert!(Figure::Ellipse { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }.rows() == 1);
    kani::cover!(arcs == MOST, "four arcs");
    kani::cover!(rows == 0, "an empty path");
}

/// `least_rows` of every path of up to four commands, and of every other figure, is never more than `rows`: the rows charged before a drawing is made never pass its cap.
#[kani::proof]
#[kani::unwind(6)]
fn the_rows_surely_made_are_never_more_than_the_rows_counted() {
    let (commands, _) = any_path();
    let figure = Figure::Path(commands);
    let least = figure.least_rows();
    let rows = figure.rows();
    assert!(least <= rows);
    for other in [
        Figure::Rect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 },
        Figure::Round { x: 0.0, y: 0.0, w: 1.0, h: 1.0, share: 0.15 },
        Figure::Ellipse { x: 0.0, y: 0.0, w: 1.0, h: 1.0 },
    ] {
        assert!(other.least_rows() == other.rows());
    }
    kani::cover!(least == rows, "every row surely made");
    kani::cover!((least < rows) & (least > 0), "a command before the first move, or an arc to the pen, or an arc of more rows");
    kani::cover!((least == 0) & (rows > 0), "a path with no move draws nothing");
}
