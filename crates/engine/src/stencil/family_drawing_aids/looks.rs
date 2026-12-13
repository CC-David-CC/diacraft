//! Pieces of drawing the stencils share: a box, a line along a one-dimensional master, a dimension's lines and an arrowhead. Every place is a share of the box or a formula, so that a
//! resize reshapes the figure (for the fixed lengths, which follow the drop factor).

use super::build::Figure;
use crate::stencil::family_general::figure::{Facts, Path, f, h, mm, w};
use crate::stencil::link_frame;

/// The whole box, outlined only.
pub(super) fn outline(fig: &mut Figure) {
    fig.pen.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open());
}

/// The line of a one-dimensional master, from its begin to its end through the middle of its height.
pub(super) fn line(fig: &mut Figure) {
    fig.pen.path(Path::from(w(0.0), h(0.5)).line(w(1.0), h(0.5)).open());
}

/// An open arrowhead `long` millimetres long at the place (`x`, `y`) pointing along `dx` (1 to the right, -1 to the left) on a level line: two strokes.
pub(super) fn arrowhead(fig: &mut Figure, x: &str, y: &str, dx: f64) {
    let back = format!("{x}{}{}", if dx > 0.0 { "-" } else { "+" }, mm(2.0));
    let up = format!("{y}+{}", mm(0.6));
    let down = format!("{y}-{}", mm(0.6));
    fig.pen.path(Path::from(f(back.clone()), f(up)).line(f(x), f(y)).line(f(back), f(down)).open());
}

/// A dimension's lines on a one-dimensional master (M18): two extension lines at its ends, from its line to its height, and the dimension line between them at the place of its first
/// handle, with an arrowhead at each end.
pub(super) fn dimension_line(fig: &mut Figure) {
    let at = if fig.pen.facts.handles.is_empty() { "Height".to_owned() } else { "Controls.Row_1.Y".to_owned() };
    fig.pen.path(Path::from(w(0.0), h(0.0)).line(w(0.0), f(at.clone())).open());
    fig.pen.path(Path::from(w(1.0), h(0.0)).line(w(1.0), f(at.clone())).open());
    fig.pen.path(Path::from(w(0.0), f(at.clone())).line(w(1.0), f(at.clone())).open());
    arrowhead(fig, "0", &at, -1.0);
    arrowhead(fig, "Width", &at, 1.0);
}

/// [`dimension_line`] of a master that drops in the box of its run: the same lines and arrowheads, laid along the line of its ends.
pub(super) fn run_dimension_line(fig: &mut Figure) {
    let at = if fig.pen.facts.handles.is_empty() { "Height".to_owned() } else { "Controls.Row_1.Y".to_owned() };
    let place = |along: &str, across: &str| {
        let (x, y) = link_frame::on_line(along, across);
        (f(x), f(y))
    };
    let stroke = |fig: &mut Figure, points: &[(&str, &str)]| {
        let mut points = points.iter().map(|(along, across)| place(along, across));
        if let Some((x, y)) = points.next() {
            fig.pen.path(points.fold(Path::from(x, y), |path, (x, y)| path.line(x, y)).open());
        }
    };
    let long = link_frame::LONG;
    stroke(fig, &[("0", "0"), ("0", &at)]);
    stroke(fig, &[(long, "0"), (long, &at)]);
    stroke(fig, &[("0", &at), (long, &at)]);
    let (up, down) = (format!("{at}+{}", mm(0.6)), format!("{at}-{}", mm(0.6)));
    let (near, far) = (mm(2.0), format!("{long}-{}", mm(2.0)));
    stroke(fig, &[(&near, &up), ("0", &at), (&near, &down)]);
    stroke(fig, &[(&far, &up), (long, &at), (&far, &down)]);
}

/// What a master draws where its stencil's drawing gives it nothing of its own: its line, or its box.
pub(super) fn plain(facts: &Facts, fig: &mut Figure) {
    if facts.one_d() { line(fig) } else { outline(fig) }
}

/// The paths of the drawing words `text` (shares of the box, `~` stroked only, `{formula}` hidden while true) on the master's box.
pub(super) fn words(fig: &mut Figure, text: &str) {
    let (width, height) = fig.pen.facts.metric_mm;
    let aspect = if height > 0.0 { width / height } else { 1.0 };
    // A box that draws nothing (`^`) is read apart: the reader joins the stroked paths of one condition into one section, and a stroke joined to that box would draw nothing.
    let (boxes, rest): (Vec<&str>, Vec<&str>) = text.split(';').map(str::trim).filter(|p| !p.is_empty()).partition(|p| p.starts_with('^'));
    for part in [boxes.join("; "), rest.join("; ")] {
        for path in crate::stencil::family_engineering_process::kit::paths(&part, aspect) {
            fig.pen.path(path);
        }
    }
}

/// The words of a master from a stencil's table, by id; `None` where the table has none.
pub(super) fn find(table: &'static [(&'static str, &'static str)], id: &str) -> Option<&'static str> {
    table.iter().find(|(known, _)| *known == id).map(|(_, text)| *text)
}

/// `path`, hidden while `formula` is true where the master holds the `User` row `cell` its menu writes, and always shown where it holds none.
pub(super) fn hide_if(path: Path, spec: &crate::stencil::MasterSpec, cell: &str, formula: &str) -> Path {
    let held = spec.catalog().is_some_and(|c| c.user.iter().any(|row| row.name == cell));
    if held { path.hidden_when(formula) } else { path }
}
