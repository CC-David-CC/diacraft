//! The drawings of the Annotations masters (M18 of each, our own): drafting marks that keep their printed size (S-R7: a drawing aid's scale is 1:1, so that a drop beyond
//! the range of eight of a page's scale keeps its size on paper, MAPSCALE's `annotations` row).

use diacraft_doc::Cell;

use super::build::Figure;
use super::looks;
use super::spec::Extra;
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::{Facts, Path, f, h, mm, w};
use crate::stencil::{MasterSpec, Units, link_frame};

/// Drawing scale's field: the page's scale, after the word (M18).
pub(super) const SCALE: [FieldText; 1] = [FieldText {
    formula: "\"SCALE: \"&FORMAT(ThePage!PageScale,\"0.## u\")&\" = \"&FORMAT(ThePage!DrawingScale,\"0.## u\")",
    shown: "SCALE:",
    char_row: 0,
    line_after: false,
}];

/// Scale symbol's field: the distance the bar stands for on the page, in its units.
pub(super) const SCALE_BAR: [FieldText; 1] =
    [FieldText { formula: "\"0      \"&FORMAT(Width,\"0.## u\")", shown: "", char_row: 0, line_after: false }];

/// The two-dimensional figures, in drawing words (shares of the box).
const WORDS: [(&str, &str); 25] = [
    ("annotations.12pt-text", "^R 0 0 1 1"),
    ("annotations.8pt-text", "^R 0 0 1 1"),
    ("annotations.6pt-text", "^R 0 0 1 1"),
    ("annotations.5-ruled-column", "^R 0 0 1 1; M 0 0 L 1 0; M 0 0.2 L 1 0.2; M 0 0.4 L 1 0.4; M 0 0.6 L 1 0.6; M 0 0.8 L 1 0.8"),
    (
        "annotations.15-ruled-column",
        "^R 0 0 1 1; M 0 0 L 1 0; M 0 0.0667 L 1 0.0667; M 0 0.1333 L 1 0.1333; M 0 0.2 L 1 0.2; M 0 0.2667 L 1 0.2667; M 0 0.3333 L 1 0.3333; \
         M 0 0.4 L 1 0.4; M 0 0.4667 L 1 0.4667; M 0 0.5333 L 1 0.5333; M 0 0.6 L 1 0.6; M 0 0.6667 L 1 0.6667; M 0 0.7333 L 1 0.7333; M 0 0.8 L 1 0.8; \
         M 0 0.8667 L 1 0.8667; M 0 0.9333 L 1 0.9333",
    ),
    ("annotations.info-line", "^R 0 0 1 1; M 0 0 L 1 0"),
    ("annotations.level", "^R 0 0 1 1; M 0 0.35 L 1 0.35; G 0.25 0.35 0.75 0.35 0.5 0.12"),
    ("annotations.datum", "^R 0 0 1 1; M 0 0.25 L 1 0.25; ~C 0.5 0.62 0.36; S 0.5 0.62 0.86 0.62 0.5 0.95; S 0.5 0.62 0.14 0.62 0.5 0.29"),
    ("annotations.ceiling", "^R 0 0 1 1; M 0 1 L 1 1; G 0.3 1 0.7 1 0.5 0.45"),
    (
        "annotations.north-arrow-1",
        "G 0.5 0.78 0.72 0.05 0.5 0.25 0.28 0.05; S 0.5 0.78 0.5 0.25 0.28 0.05; M 0.42 0.83 L 0.42 0.98 L 0.58 0.83 L 0.58 0.98",
    ),
    (
        "annotations.north-arrow-2",
        "~C 0.5 0.42 0.38; G 0.5 0.8 0.58 0.42 0.5 0.04 0.42 0.42; S 0.5 0.8 0.58 0.42 0.42 0.42; M 0.43 0.85 L 0.43 0.99 L 0.57 0.85 L 0.57 0.99",
    ),
    (
        "annotations.north-arrow-3",
        "G 0.5 0.8 0.56 0.46 0.9 0.4 0.56 0.34 0.5 0 0.44 0.34 0.1 0.4 0.44 0.46; S 0.5 0.8 0.56 0.46 0.44 0.46; M 0.43 0.85 L 0.43 0.99 L 0.57 0.85 L 0.57 0.99",
    ),
    (
        "annotations.north-arrow-4",
        "M 0.5 0 L 0.5 0.8; M 0.15 0.4 L 0.85 0.4; S 0.5 0.8 0.62 0.55 0.38 0.55; M 0.43 0.85 L 0.43 0.99 L 0.57 0.85 L 0.57 0.99",
    ),
    (
        "annotations.north-arrow-5",
        "~C 0.5 0.42 0.38; G 0.5 0.78 0.66 0.12 0.5 0.26 0.34 0.12; S 0.5 0.78 0.5 0.26 0.34 0.12; M 0.43 0.85 L 0.43 0.99 L 0.57 0.85 L 0.57 0.99",
    ),
    ("annotations.drawing-scale", "^R 0 0 1 1; M 0 0 L 1 0"),
    (
        "annotations.scale-symbol",
        "S 0 0.55 0.2 0.55 0.2 1 0 1; ~R 0.2 0.55 0.4 1; S 0.4 0.55 0.6 0.55 0.6 1 0.4 1; ~R 0.6 0.55 0.8 1; S 0.8 0.55 1 0.55 1 1 0.8 1; ~R 0 0.55 1 1",
    ),
    ("annotations.revision-cloud", ""),
    ("annotations.note-symbol", "~G 0 0 0.75 0 1 0.5 0.75 1 0 1"),
    ("annotations.reference-triangle", "~G 0 0 1 0 0.5 1"),
    ("annotations.reference-rectangle", "~R 0 0 1 1"),
    ("annotations.reference-hexagon", "~G 0.25 0 0.75 0 1 0.5 0.75 1 0.25 1 0 0.5"),
    ("annotations.reference-oval", "~O 0.5 0.5 0.5 0.5"),
    ("annotations.reference-circle", "~O 0.5 0.5 0.5 0.5; M 0 0.5 L 1 0.5"),
    ("annotations.12pt-text-box", ""),
    ("annotations.none", ""),
];

/// Draws a master of the stencil.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    match short {
        // These callouts have a size rule of their own: `own_frames.rs` draws them on the frame it gives.
        "callout-curved" | "callout-bent" | "callout-straight" | "reference-callout-2" | "oval-callout" | "box-callout" => {}
        "circle-callout" | "reference-callout-1" => framed_callout(short, fig),
        "break-line" => {
            // A straight line with a zigzag in its middle, whose size the handle sets.
            let size = "Controls.Row_1.Y";
            fig.pen.path(
                Path::from(w(0.0), h(0.0))
                    .line(f(format!("Width*0.5-{}", mm(1.5))), h(0.0))
                    .line(f(format!("Width*0.5-{}", mm(0.75))), f(size))
                    .line(f(format!("Width*0.5+{}", mm(0.75))), f(format!("-{size}")))
                    .line(f(format!("Width*0.5+{}", mm(1.5))), h(0.0))
                    .line(w(1.0), h(0.0))
                    .open(),
            );
        }
        "section-1" | "section-2" | "section-3" | "reference-plane-site" | "reference-plane-1" | "reference-plane-2" | "benchmark" => {
            section(spec, short, fig)
        }
        "revision-cloud" => cloud(fig),
        _ => match looks::find(&WORDS, spec.id) {
            Some(text) if !text.is_empty() => looks::words(fig, text),
            _ => looks::plain(facts, fig),
        },
    }
}

/// A callout whose leader runs from the circle round its begin end to its end; the first handle sets the circle's size. Both drop in the box of their run (their M5 Width and Height), so their
/// lines are laid along it.
fn framed_callout(short: &str, fig: &mut Figure) {
    let r = "ABS(Controls.Row_1)";
    let on_run = |along: &str| {
        let (x, y) = link_frame::on_line(along, "0");
        (f(x), f(y))
    };
    fig.pen.path(Path::ellipse((w(0.0), h(0.0)), f(r), f(r)).open());
    if short == "reference-callout-1" {
        let ((x0, y0), (x1, y1)) = (on_run(&format!("-{r}")), on_run(r));
        fig.pen.path(Path::from(x0, y0).line(x1, y1).open());
    }
    let (x, y) = on_run(r);
    fig.pen.path(Path::from(x, y).line(w(1.0), h(1.0)).open());
    // The words stay along the leader: the box of an upright run has no width to hold them.
    fig.pen.length("TxtWidth", link_frame::LONG.to_owned());
    fig.pen.length("TxtHeight", "0".to_owned());
    fig.pen.set("TxtAngle", Cell::with_formula("ATAN2(Height,Width)", None));
}

/// A section line, a reference plane or a benchmark: the line, and its marks at its ends drawn round them (a circle of a fixed size, an arrowhead).
fn section(spec: &MasterSpec, short: &str, fig: &mut Figure) {
    let r = mm(2.5);
    fig.pen.path(Path::from(w(0.0), h(0.0)).line(w(1.0), h(0.0)).open());
    let circle = |fig: &mut Figure, at: &str| fig.pen.path(Path::ellipse((f(at), h(0.0)), f(r.clone()), f(r.clone())).open());
    match short {
        "section-1" => {
            circle(fig, "0");
            circle(fig, "Width");
        }
        "section-2" | "section-3" => {
            looks::arrowhead(fig, "0", "0", -1.0);
            looks::arrowhead(fig, "Width", "0", 1.0);
        }
        "reference-plane-site" => {
            let top = Path::ellipse((f(format!("Width+{r}")), h(0.0)), f(r.clone()), f(r.clone())).open();
            let bottom = Path::ellipse((f(format!("-{r}")), h(0.0)), f(r.clone()), f(r.clone())).open();
            fig.pen.path(looks::hide_if(top, spec, "Ends", "User.Ends=2"));
            fig.pen.path(looks::hide_if(bottom, spec, "Ends", "User.Ends=1"));
        }
        "reference-plane-1" | "reference-plane-2" => {
            fig.pen.path(Path::ellipse((f(format!("Width+{r}")), h(0.0)), f(r.clone()), f(r.clone())).open());
            if short == "reference-plane-2" {
                fig.pen.path(Path::from(f("Width"), h(0.0)).line(f(format!("Width+{r}*2")), h(0.0)).open());
            }
        }
        _ => {
            // Benchmark: a small triangle mark at its end.
            let s = mm(1.5);
            fig.pen.path(
                Path::polygon(vec![(f(format!("Width-{s}")), h(0.0)), (f(format!("Width+{s}")), h(0.0)), (f("Width"), f(format!("-{s}")))]).open(),
            );
        }
    }
}

/// A revision cloud: scallops along the box's four sides, outlined, not filled.
fn cloud(fig: &mut Figure) {
    const ACROSS: usize = 8;
    const UP: usize = 5;
    let mut path = Path::from(w(0.0), h(0.0));
    let bump = |k: f64| crate::stencil::family_general::figure::E::N(k);
    for i in 0..ACROSS {
        let (a, b) = (i as f64 / ACROSS as f64, (i + 1) as f64 / ACROSS as f64);
        path = path.arc((w(b), h(0.0)), (w((a + b) / 2.0), h(-0.05)), bump(1.0));
    }
    for i in 0..UP {
        let (a, b) = (i as f64 / UP as f64, (i + 1) as f64 / UP as f64);
        path = path.arc((w(1.0), h(b)), (w(1.05), h((a + b) / 2.0)), bump(1.0));
    }
    for i in 0..ACROSS {
        let (a, b) = (1.0 - i as f64 / ACROSS as f64, 1.0 - (i + 1) as f64 / ACROSS as f64);
        path = path.arc((w(b), h(1.0)), (w((a + b) / 2.0), h(1.05)), bump(1.0));
    }
    for i in 0..UP {
        let (a, b) = (1.0 - i as f64 / UP as f64, 1.0 - (i + 1) as f64 / UP as f64);
        path = path.arc((w(0.0), h(b)), (w(-0.05), h((a + b) / 2.0)), bump(1.0));
    }
    fig.pen.path(path.open());
}
