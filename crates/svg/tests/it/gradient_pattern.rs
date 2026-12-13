//! A gradient's layout in the shape's unit box and the 6 point cell of a hatch, as an SVG file says them.
//!
//! Pages are 4 by 4 inches, so at 96 pixels to the inch paper inch `(x, y)` (y up) is at pixel `(96 x, 384 - 96 y)`.

use diacraft_doc::RowKey;
use diacraft_opc::xml::El;
use diacraft_svg::SvgOptions;
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// A 2 by 1 inch box at (1, 1) filled by the pattern `number`, black marks on white, no outline.
fn hatched(number: &str) -> ShapeBuilder {
    rect(1, 1.0, 1.0, 2.0, 1.0).cell("FillPattern", number).cell("FillForegnd", "#000000").cell("FillBkgnd", "#FFFFFF").cell("LinePattern", "0")
}

/// The lines of the hatch in the file: each as its two ends in pixels.
fn hatch_lines(root: &El) -> Vec<[(f64, f64); 2]> {
    let marks: Vec<&El> = named(root, "path").into_iter().filter(|p| p.attr("stroke") == Some("#000000")).collect();
    assert!(!marks.is_empty(), "the file has marks");
    marks.iter().flat_map(|p| points(attr(p, "d")).chunks(2).filter(|c| c.len() == 2).map(|c| [c[0], c[1]]).collect::<Vec<_>>()).collect()
}

/// The distinct values of `key` over the lines of one direction, in order, and that they are `period` pixels apart.
fn period_of(lines: &[[(f64, f64); 2]], picks: impl Fn((f64, f64), (f64, f64)) -> bool, key: impl Fn((f64, f64)) -> f64, period: f64) {
    let mut at: Vec<f64> = lines.iter().filter(|l| picks(l[0], l[1])).map(|l| key(l[0])).collect();
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    assert!(at.len() >= 4, "at least four lines: {at:?}");
    for pair in at.windows(2) {
        assert!((pair[1] - pair[0] - period).abs() < 0.02, "a line every {period} pixels, got {} apart ({at:?})", pair[1] - pair[0]);
    }
}

fn horizontal(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.1 - b.1).abs() < 0.01
}

fn vertical(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 0.01
}

/// On the page a rising line of paper (y up) runs up and to the right in pixels, where `x + y` is the same along it.
fn rising(a: (f64, f64), b: (f64, f64)) -> bool {
    ((a.0 + a.1) - (b.0 + b.1)).abs() < 0.02 && !horizontal(a, b)
}

fn falling(a: (f64, f64), b: (f64, f64)) -> bool {
    ((a.0 - a.1) - (b.0 - b.1)).abs() < 0.02 && !horizontal(a, b)
}

fn lines_of(number: &str) -> Vec<[(f64, f64); 2]> {
    let (_, root) = export(&one_page(vec![hatched(number)]), &SvgOptions::default());
    hatch_lines(&root)
}

#[test]
fn pat_v9_a_hatch_repeats_every_six_points_along_x_and_y() {
    // Pattern 2, one rising diagonal a cell: `x + y` steps by 8 pixels (6 points), so the diagonals lie 8 / sqrt(2) = 5.657 pixels apart, square to them.
    // DiaCraft 0.2.6 drew them 7.2 points apart.
    period_of(&lines_of("2"), rising, |a| a.0 + a.1, 8.0);
    // Pattern 6, spaced horizontal lines: a line every 8 pixels along y.
    period_of(&lines_of("6"), horizontal, |a| a.1, 8.0);
    // Pattern 7, vertical lines, and 5, falling diagonals.
    period_of(&lines_of("7"), vertical, |a| a.0, 8.0);
    period_of(&lines_of("5"), falling, |a| a.0 - a.1, 8.0);
    // The grid and the lattice, in both directions.
    let grid = lines_of("3");
    period_of(&grid, horizontal, |a| a.1, 8.0);
    period_of(&grid, vertical, |a| a.0, 8.0);
    let lattice = lines_of("4");
    period_of(&lattice, rising, |a| a.0 + a.1, 8.0);
    period_of(&lattice, falling, |a| a.0 - a.1, 8.0);
}

#[test]
fn the_close_hatches_put_two_lines_in_a_cell_of_six_points() {
    // Our artwork inside the cell: the heavy and the thin close hatches are two lines a cell, so they repeat every 4 pixels and every 8.
    period_of(&lines_of("13"), horizontal, |a| a.1, 4.0);
    period_of(&lines_of("14"), vertical, |a| a.0, 4.0);
    period_of(&lines_of("15"), falling, |a| a.0 - a.1, 4.0);
    period_of(&lines_of("16"), rising, |a| a.0 + a.1, 4.0);
    period_of(&lines_of("19"), horizontal, |a| a.1, 4.0);
    period_of(&lines_of("20"), vertical, |a| a.0, 4.0);
    period_of(&lines_of("21"), falling, |a| a.0 - a.1, 4.0);
    period_of(&lines_of("22"), rising, |a| a.0 + a.1, 4.0);
    let fine = lines_of("23");
    period_of(&fine, horizontal, |a| a.1, 4.0);
    period_of(&fine, vertical, |a| a.0, 4.0);
}

/// `t` at the pixel `p` of the one linear gradient of the file: the point taken back into the gradient's own space and projected on its line.
fn t_at(root: &El, p: (f64, f64)) -> f64 {
    let gradients = named(root, "linearGradient");
    assert_eq!(gradients.len(), 1, "one gradient");
    let g = gradients[0];
    let number = |name: &str| attr(g, name).parse::<f64>().expect("a number");
    let (x1, y1, x2, y2) = (number("x1"), number("y1"), number("x2"), number("y2"));
    let m = numbers(attr(g, "gradientTransform"));
    assert_eq!(m.len(), 6, "a matrix");
    let det = m[0] * m[3] - m[1] * m[2];
    let (dx, dy) = (p.0 - m[4], p.1 - m[5]);
    let (qx, qy) = ((m[3] * dx - m[2] * dy) / det, (-m[1] * dx + m[0] * dy) / det);
    let (ex, ey) = (x2 - x1, y2 - y1);
    ((qx - x1) * ex + (qy - y1) * ey) / (ex * ex + ey * ey)
}

#[test]
fn grad_v5_the_file_lays_a_linear_gradient_out_in_the_shapes_unit_box() {
    // The 2 by 1 box from paper (1, 1): pixels x 96 to 288, y 192 to 288.
    let sb = rect(1, 1.0, 1.0, 2.0, 1.0)
        .cell("LinePattern", "0")
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientAngle", &std::f64::consts::FRAC_PI_4.to_string())
        .row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopColor", "#000000")
        .row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopPosition", "0")
        .row_cell("FillGradient", None, RowKey::Ix(1), "GradientStopColor", "#C80064")
        .row_cell("FillGradient", None, RowKey::Ix(1), "GradientStopPosition", "1");
    let (_, root) = export(&one_page(vec![sb]), &SvgOptions::default());
    for (pixel, want, what) in [
        ((192.0, 240.0), 0.5, "the centre"),
        ((192.0, 192.0), 0.146_446_609, "the middle of the top edge"),
        ((192.0, 288.0), 0.853_553_391, "the middle of the bottom edge"),
        ((96.0, 192.0), -0.207_106_781, "the top-left corner"),
    ] {
        let t = t_at(&root, pixel);
        assert!((t - want).abs() < 0.001, "{what}: t {t}, expected {want}");
    }
}
