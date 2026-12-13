//! The drawings of Gantt Chart Shapes (M18): DiaCraft's own table look. The frame's drop builds the chart of the other parts
//! (`crate::schedule::gantt`); each part drawn here is also a master a person may drop alone.

use diacraft_doc::Cell;

use super::build::{Figure, words_member};
use super::calendar::boxed;
use super::spec::Extra;
use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::family_general::figure::{Facts, Member, Path, f, h, mm_member, w};

/// The whole box, stroked.
fn frame() -> Path {
    Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
}

/// The whole box, painted nothing: the outline of a text shape that a file draws as a box when it has none.
fn bare() -> Path {
    let mut path = frame();
    path.fill = false;
    path.stroke = false;
    path
}

/// A colour of DiaCraft's palette, as a formula.
fn rgb(r: u8, g: u8, b: u8) -> Cell {
    Cell::with_formula(&format!("RGB({r},{g},{b})"), None)
}

/// Draws the master `facts` names.
pub(super) fn draw(facts: &'static Facts, _: &'static Extra, fig: &mut Figure) {
    let kind = facts.id.strip_prefix("gantt.").unwrap_or(facts.id);
    let pen = &mut fig.pen;
    match kind {
        // A header band for the timescale over the task rows, and data columns on the left (M18): the frame a drop fills.
        "gantt-chart-frame" => {
            pen.path(frame());
            // The header band is 12.5 mm high (`User.HeaderHeight`), as the chart a drop builds has it.
            let header = format!("Height-{}", mm_like(12.5));
            pen.path(Path::from(w(0.0), f(header.clone())).line(w(1.0), f(header)).open());
        }
        // A data column: its header band at the top, which shows the column's name (M6).
        "column" => {
            pen.path(frame());
            pen.path(Path::from(w(0.0), h(0.875)).line(w(1.0), h(0.875)).open());
            text_block(fig, (0.5, 0.9375), (1.0, 0.125));
        }
        // A task row: its number in a cell at the left (M6).
        // The cell is 12.7 mm wide, the chart's ID column, whatever the row's length.
        "row" => {
            pen.path(frame());
            let cell = mm_like(12.7);
            pen.path(Path::from(f(cell.clone()), h(0.0)).line(f(cell.clone()), h(1.0)).open());
            for (name, formula) in [
                ("TxtPinX", format!("{cell}*0.5")),
                ("TxtPinY", "Height*0.5".to_owned()),
                ("TxtWidth", cell.clone()),
                ("TxtHeight", "Height*1".to_owned()),
                ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
                ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
            ] {
                fig.pen.length(name, formula);
            }
        }
        "task-bar" => task_bar(fig),
        "milestone" => milestone(fig),
        // A link from the finish of one task to the start of the next (M18), which `own_frames.rs` draws. Its arrowhead is the figure's own: no line end (whose box no source
        // measures) is written.
        "link-lines" => fig.own_arrows = true,
        // A title, a text block: words on no painted figure.
        "title" | "text-block-8pt" | "text-block-10pt" | "text-block-12pt" => pen.path(bare()),
        "legend" => legend(fig),
        // The leaders of the callouts have a size rule of their own: `own_frames.rs` draws them.
        "horizontal-callout" | "right-angle-horizontal" => {}
        // A grey band over the days nobody works.
        // (The reference's band is hatched, pattern 24, which DiaCraft does not draw: its band is a solid tint.)
        "non-working-time" => {
            pen.path(frame());
            pen.set("FillForegnd", rgb(222, 226, 232));
            fig.fill_pattern = Some(1);
        }
        // A cell of a data column, of the primary timescale or of the secondary timescale: a thin box that shows one value.
        _ => pen.path(frame()),
    }
}

/// A fixed length of a one-dimensional shape, in its own frame.
fn mm_like(mm: f64) -> String {
    crate::stencil::family_general::figure::mm(mm)
}

/// The text block as shares of the box: its middle and its size.
fn text_block(fig: &mut Figure, (x, y): (f64, f64), (width, height): (f64, f64)) {
    let n = crate::stencil::number_text;
    for (name, formula) in [
        ("TxtPinX", format!("Width*{}", n(x))),
        ("TxtPinY", format!("Height*{}", n(y))),
        ("TxtWidth", format!("Width*{}", n(width))),
        ("TxtHeight", format!("Height*{}", n(height))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        fig.pen.length(name, formula);
    }
}

/// A bar over the task's days with the part done drawn inside it (`Prop.PercentComplete`), and the words beside it.
fn task_bar(fig: &mut Figure) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    fig.pen.member(boxed("Bar", (0.5, 0.5), (1.0, 0.4)));
    let done = format!("MAX(0,MIN(100,{g}!Prop.PercentComplete))/100");
    let progress = Member {
        frame: Some([format!("{g}!Width*{done}*0.5"), format!("{g}!Height*0.5"), format!("{g}!Width*{done}"), format!("{g}!Height*0.267")]),
        ..Member::new("Progress", vec![frame()])
    };
    fig.pen.member(progress.cell("FillForegnd", Cell::with_formula(&format!("SHADE({g}!FillForegnd,40)"), None)));
    fig.text_member(words_member("Text"));
}

/// A diamond 3 mm across on the task's one day (TimebarType 2 against a bar's 0): a task of no duration.
fn milestone(fig: &mut Figure) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let side = mm_member(3.0);
    let diamond = Member {
        frame: Some([format!("{g}!Width*0.5"), format!("{g}!Height*0.5"), side.clone(), side]),
        ..Member::new("Diamond", vec![Path::shares(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)])])
    };
    fig.pen.member(diamond.cell("FillForegnd", Cell::with_formula(&format!("SHADE({g}!FillForegnd,40)"), None)));
    fig.text_member(words_member("Text"));
}

/// A frame with the word Legend and three labelled swatches in a row (M4 and M18).
fn legend(fig: &mut Figure) {
    fig.pen.member(boxed("Frame", (0.5, 0.5), (1.0, 1.0)));
    for (name, x, words) in [("Scheduled", 0.18, "Scheduled"), ("Actual", 0.5, "Actual"), ("Current", 0.82, "Current")] {
        let mut swatch = boxed(name, (x, 0.36), (0.3, 0.52));
        swatch.text = Some(words);
        fig.pen.member(swatch);
    }
    let mut title = boxed("Title", (0.5, 0.869), (1.0, 0.262));
    title.paths = vec![bare()];
    title.text = Some("Legend:");
    fig.text_member(title);
}
