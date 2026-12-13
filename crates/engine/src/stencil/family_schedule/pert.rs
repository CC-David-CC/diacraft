//! The drawings of PERT Chart Shapes (S-R7 and M18): the task boxes as groups of labelled cells, the summarisation structure, the
//! connectors, the legend and the callouts. Our rule, S-R7: a task box computes nothing; its cells show their labels until a person types the values, and the task's name
//! stands on the box's name band, the last member, which typing on the box reaches.

use super::build::Figure;
use super::calendar::boxed;
use super::spec::Extra;
use crate::stencil::family_general::figure::{Facts, Member, Path, f, h, w};

/// A labelled cell of a task box.
fn cell(name: &'static str, centre: (f64, f64), size: (f64, f64)) -> Member {
    let mut member = boxed(name, centre, size).text_size(6.0);
    member.text = Some(name);
    member
}

/// The task's name band, which holds the words typed on the box.
fn name_band(centre: (f64, f64), size: (f64, f64)) -> Member {
    let mut member = boxed("Task Name", centre, size);
    member.text = Some("Task Name");
    member
}

/// Draws the master `facts` names.
pub(super) fn draw(facts: &'static Facts, _: &'static Extra, fig: &mut Figure) {
    let kind = facts.id.strip_prefix("pert.").unwrap_or(facts.id);
    let third = 1.0 / 3.0;
    match kind {
        // Three bands: early start, duration and early finish over the name, and late start, slack and late finish under it (S-R7).
        "pert-1" => {
            for (k, name) in ["Early Start", "Duration", "Early Finish"].into_iter().enumerate() {
                fig.pen.member(cell(name, ((k as f64 + 0.5) * third, 1.0 - third / 2.0), (third, third)));
            }
            for (k, name) in ["Late Start", "Slack", "Late Finish"].into_iter().enumerate() {
                fig.pen.member(cell(name, ((k as f64 + 0.5) * third, third / 2.0), (third, third)));
            }
            fig.text_member(name_band((0.5, 0.5), (1.0, third)));
        }
        // The name in the top band and a grid of four cells below it (S-R7).
        "pert-2" => {
            for (name, x, y) in [
                ("Scheduled Start", 0.25, 0.5),
                ("Scheduled Finish", 0.75, 0.5),
                ("Actual Start", 0.25, third / 2.0),
                ("Actual Finish", 0.75, third / 2.0),
            ] {
                fig.pen.member(cell(name, (x, y), (0.5, third)));
            }
            fig.text_member(name_band((0.5, 1.0 - third / 2.0), (1.0, third)));
        }
        // Two stacked rectangles of equal size with a short line from the upper one's bottom edge, which its handle moves (M18).
        "summarization-structure" => {
            fig.pen.member(boxed("Lower", (0.5, 0.25), (1.0, 0.5)));
            let mut upper = boxed("Upper", (0.5, 0.75), (1.0, 0.5));
            upper.text = Some("Summarization Structure");
            fig.text_member(upper);
            fig.pen.path(Path::from(w(0.5), h(0.5)).line(f("Controls.Row_1"), f("Controls.Row_1.Y")).open());
        }
        // A straight line whose handle bends it into two straight legs (M18).
        "line-connector" => {
            fig.pen.path(Path::from(f("0"), f("0")).line(f("Controls.Row_1"), f("Controls.Row_1.Y")).line(w(1.0), f("0")).open());
        }
        // One arc from begin to end through its handle, which sets how far it bows (M18).
        "line-curve-connector" => {
            fig.pen.path(
                Path::from(f("0"), f("0"))
                    .arc((w(1.0), f("0")), (f("Controls.Row_1"), f("Controls.Row_1.Y")), crate::stencil::family_general::figure::E::N(1.0))
                    .open(),
            );
        }
        // A frame with the word Legend and three labelled swatches in a row (M18).
        "legend" => {
            fig.pen.member(boxed("Frame", (0.5, 0.5), (1.0, 1.0)));
            for (name, x) in [("Scheduled", 0.18), ("Actual", 0.5), ("Current", 0.82)] {
                let mut swatch = boxed(name, (x, 0.36), (0.3, 0.52));
                swatch.text = Some(name);
                fig.pen.member(swatch);
            }
            let mut title = boxed("Title", (0.5, 0.869), (1.0, 0.262));
            if let Some(path) = title.paths.first_mut() {
                path.fill = false;
                path.stroke = false;
            }
            title.text = Some("Legend:");
            fig.text_member(title);
        }
        // A text block with a leader from its side to the begin point (M18), straight or in two legs at a right angle, has a size rule of its own: `own_frames.rs` draws it.
        _ => {}
    }
}
