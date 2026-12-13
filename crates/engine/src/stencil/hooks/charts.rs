//! The laws of the infographics' handles and the item of Pie Slice: a drag of a chart's or a
//! pictogram's handle writes the shares of its data, and Add 1% adds a per cent. The masters' figures are the family's (`family_infographics`), which reads the round charts here.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value as Json, json};

use crate::draw::Problem;
use crate::draw::actions::Handler;
use crate::draw::sheet::{Write, apply};
use crate::sheetview::Target;
use crate::stencil::number_text;

/// The writes of a drag of a pictogram's or a chart's handle of the master `master`; `None` for every other master and for a handle with no law.
pub(super) fn drag(master: &str, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Json> {
    if master.starts_with("pictogram.") {
        pictogram_writes(doc, page, id, row, delta)
    } else if master.starts_with("statistical-infographic.") {
        chart_writes(master, doc, page, id, row, delta)
    } else {
        None
    }
}

/// Add 1% of Pie Slice.
pub(in crate::stencil) const ADD_ONE_PER_CENT: Handler = Handler { key: "add_one_per_cent", word: "add_one_per_cent", run: add_one_per_cent };

/// How a chart is laid out round its middle.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::stencil) enum Round {
    /// A whole turn from the top, clockwise.
    Whole,
    /// Half a turn from the left over the top.
    Half,
}

impl Round {
    /// The turn the shares start at and the turn they cover.
    pub(in crate::stencil) fn span(self) -> (f64, f64) {
        match self {
            Round::Whole => (0.0, 1.0),
            Round::Half => (-0.25, 0.5),
        }
    }
}

/// What a round chart is: how many shares, whole or half, and where its hole's handle is (`None` for a pie).
pub(in crate::stencil) struct RoundChart {
    pub shares: usize,
    pub round: Round,
    /// The handle (from 0) whose place sets the hole, and whether it stands right of the middle.
    pub hole: Option<(usize, bool)>,
}

/// The round chart the master `id` is, if it is one: its figure and its handles' law read it.
pub(in crate::stencil) fn round_chart(id: &str) -> Option<RoundChart> {
    let (shares, round, hole) = match id.strip_prefix("statistical-infographic.")? {
        "pie-chart" => (1, Round::Whole, None),
        "semi-pie-chart" => (1, Round::Half, None),
        "donut-and-pie-chart" | "donut-and-pie-chart-2" => (1, Round::Whole, Some((0, false))),
        "semi-donut-and-pie-chart" | "semi-donut-and-pie-chart-2" => (1, Round::Half, Some((0, true))),
        "multi-data-donut-and-pie-chart" | "multi-data-semi-donut-and-pie-chart" => {
            let round = if id.contains("semi") { Round::Half } else { Round::Whole };
            (3, round, Some((2, false)))
        }
        _ => return None,
    };
    Some(RoundChart { shares, round, hole })
}

/// The handles of a round chart that write its data (the measured ones), by place from 0, and the share each ends.
fn share_handle(id: &str, at: usize) -> Option<usize> {
    let ok = match id.strip_prefix("statistical-infographic.")? {
        "pie-chart" | "semi-pie-chart" => at == 0,
        "donut-and-pie-chart" | "donut-and-pie-chart-2" | "semi-donut-and-pie-chart" | "semi-donut-and-pie-chart-2" => at == 1,
        "multi-data-donut-and-pie-chart" => at == 0,
        "multi-data-semi-donut-and-pie-chart" => at <= 1,
        _ => false,
    };
    if !ok {
        return None;
    }
    Some(match id {
        "statistical-infographic.donut-and-pie-chart"
        | "statistical-infographic.donut-and-pie-chart-2"
        | "statistical-infographic.semi-donut-and-pie-chart"
        | "statistical-infographic.semi-donut-and-pie-chart-2" => 0,
        _ => at,
    })
}

/// A number a cell of the shape `id` works out to.
fn number(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

/// The place (from 0) of a handle a drag names: `Row_<n>` or the place itself.
fn place_of(row: &str) -> Option<usize> {
    row.strip_prefix("Row_").and_then(|n| n.parse::<usize>().ok()).and_then(|n| n.checked_sub(1)).or_else(|| row.parse::<usize>().ok())
}

/// A share in whole per cents, held to 0 to 1.
fn whole_per_cent(share: f64) -> f64 {
    if share.is_finite() { (share.clamp(0.0, 1.0) * 100.0).round() / 100.0 } else { 0.0 }
}

/// The text of a share as a per cent a formula writes (`25%`).
fn per_cent(share: f64) -> String {
    format!("{}%", number_text((share * 100.0).round()))
}

/// The drag law of a chart's handle: the writes of the data rows, or `None` for the generic rule.
fn chart_writes(master: &str, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Json> {
    let at = place_of(row)?;
    let next = at.checked_add(1)?;
    let cell = |name: &str| number(doc, page, id, &CellAddr::direct(name));
    let handle = |axis: &str| number(doc, page, id, &CellAddr::in_row("Control", None, RowKey::name(format!("Row_{next}").as_str()), axis));
    let (hx, hy) = (handle("X")? + delta.0, handle("Y")? + delta.1);
    let (width, height) = (cell("Width")?, cell("Height")?);
    let data = |k: usize| {
        number(doc, page, id, &CellAddr::in_row("Property", None, RowKey::name(format!("Data{k}").as_str()), "Value")).unwrap_or(0.0).clamp(0.0, 1.0)
    };
    let write = |k: usize, share: f64| json!({"page": page, "id": id, "cell": format!("Prop.Data{k}"), "formula": per_cent(share)});
    let short = master.strip_prefix("statistical-infographic.")?;
    if let Some(chart) = round_chart(master) {
        let share = share_handle(master, at)?;
        let (start, span) = chart.round.span();
        // The turn of the point, clockwise from the top, from -0.5 to 0.5, and for a whole chart from 0 to 1.
        let turn = (std::f64::consts::FRAC_PI_2 - (hy - height / 2.0).atan2(hx - width / 2.0)) / std::f64::consts::TAU;
        let mut turn = turn - turn.round();
        if chart.round == Round::Whole && turn < 0.0 {
            turn += 1.0;
        }
        let ended = whole_per_cent((turn - start) / span);
        return Some(if chart.shares == 1 { share_writes(page, id, ended) } else { boundary(share, ended, &data, &write) });
    }
    match (short, at) {
        ("pie-slice", 0) => {
            let mut turn = hy.atan2(hx) / std::f64::consts::TAU;
            if turn < 0.0 {
                turn += 1.0;
            }
            Some(json!({"writes": [write(1, whole_per_cent(turn))]}))
        }
        ("horizontal-bar", 0) => Some(share_writes(page, id, whole_per_cent(hx / width))),
        ("vertical-bar", 0) => Some(share_writes(page, id, whole_per_cent(hy / height))),
        ("3d-vertical-bar", 0) => Some(share_writes(page, id, whole_per_cent(hy / (height - width * 0.25)))),
        ("multi-data-horizontal-bar", 0 | 1) => Some(boundary(at, whole_per_cent(hx / width), &data, &write)),
        // The first handle of the upright multi-data bars ends the first two shares (from the top), the second the first.
        ("multi-data-vertical-bar", 0) => Some(boundary(1, whole_per_cent(1.0 - hy / height), &data, &write)),
        ("3d-multi-data-vertical-bar", 0 | 1) => Some(boundary(1 - at, whole_per_cent(1.0 - hy / (height - width * 0.25)), &data, &write)),
        _ => None,
    }
}

/// The writes that move the end of the first `k + 1` shares of three to `ended` (a share of the whole): the share before keeps its start, the next one takes
/// what the move leaves, and the end of the others stays.
fn boundary(k: usize, ended: f64, data: &dyn Fn(usize) -> f64, write: &dyn Fn(usize, f64) -> Json) -> Json {
    let (a, b) = (data(1), data(2));
    if k == 0 {
        let first = ended.min(a + b);
        json!({"writes": [write(1, first), write(2, whole_per_cent(a + b - first))]})
    } else {
        let end = ended.max(a);
        json!({"writes": [write(2, whole_per_cent(end - a)), write(3, whole_per_cent(1.0 - end))]})
    }
}

/// Add 1% of Pie Slice: `Data 1` one per cent more, at most the whole turn, in one step.
fn add_one_per_cent(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let now = number(doc, page, id, &CellAddr::in_row("Property", None, RowKey::name("Data1"), "Value"))
        .ok_or_else(|| Problem::bad(format!("shape {id} has no Data 1 row to add one per cent to")))?;
    let next = whole_per_cent(now + 0.01);
    let write = Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::in_row("Property", None, RowKey::name("Data1"), "Value"),
        text: per_cent(next),
        force: false,
    };
    apply(doc, &[write], true).map(|_| ())
}

/// The share a handle at `x` of a row `width` long stands for, in whole per cents.
pub(in crate::stencil) fn share_at(x: f64, width: f64) -> f64 {
    if width <= 0.0 || !x.is_finite() {
        return 0.0;
    }
    ((x / width).clamp(0.0, 1.0) * 100.0).round() / 100.0
}

/// The writes of `Data 1` and `Data 2` for the share `share` (and the charts' share handles).
fn share_writes(page: u32, id: u32, share: f64) -> Json {
    json!({"writes": [
        {"page": page, "id": id, "cell": "Prop.Data1", "formula": per_cent(share)},
        {"page": page, "id": id, "cell": "Prop.Data2", "formula": per_cent(1.0 - share)},
    ]})
}

/// The drag law of a pictogram's handle: `delta` is the drag in the shape's frame.
fn pictogram_writes(doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Json> {
    if row != "Row_1" && row != "0" {
        return None;
    }
    let x = number(doc, page, id, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X"))?;
    let width = number(doc, page, id, &CellAddr::direct("Width"))?;
    Some(share_writes(page, id, share_at(x + delta.0, width)))
}

#[cfg(kani)]
mod kani_proofs {
    //! A share of a chart's handle in whole per cents.
    use super::*;

    /// `whole_per_cent` for **every** number, NaN and both infinities included: a finite share from 0 to 1, 0 for a number that is not finite, 0 or 1 for one past either
    /// end, and never more than half a per cent from a share inside.
    #[kani::proof]
    fn a_share_in_whole_per_cents_is_from_0_to_1() {
        let share: f64 = kani::any();
        let got = whole_per_cent(share);
        assert!(got.is_finite() && (0.0..=1.0).contains(&got));
        if !share.is_finite() || share <= 0.0 {
            assert!(got == 0.0);
        } else if share >= 1.0 {
            assert!(got == 1.0);
        } else {
            assert!((got - share).abs() <= 0.005 + 1e-12);
        }
        kani::cover!(share.is_nan(), "not a number");
        kani::cover!((share > 0.0) & (share < 1.0) & (got > 0.0), "a share inside");
        kani::cover!(share > 1.0, "past the end");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_row_of_the_largest_whole_number_is_refused_without_a_panic() {
        let doc = diacraft_doc::Document::new_blank();
        let master = "statistical-infographic.multi-data-horizontal-bar";
        let largest = usize::MAX.to_string();
        assert_eq!(place_of(&largest), Some(usize::MAX));
        assert!(drag(master, &doc, 1, 1, &largest, (0.0, 0.0)).is_none());
    }
}
