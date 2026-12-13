//! The kinds of cross-functional flowchart File > New offers: the template's own drawing, and three variants that lay their lanes out in a
//! given way and hold a sample flowchart on them. The sizes of the lanes and the frame are those the research census read on 2026-12-11; the samples' words and places are ours.
//!
//! A variant is drawn by the commands a person's work runs (`swimlane.create`, `shape.drop`, `connector.add` and the rest), in a session of its own that holds the template's empty
//! page (`cmd/file.rs`), so what it makes is what those commands make.
//!
//! Our rule where the census is silent. The census read the Horizontal drawing in metric units and the Shared Process and Vertical drawings in US units. Horizontal in
//! US units takes the Shared Process sizes, Shared Process in metric units the Horizontal ones, and Vertical in metric units has four lanes 40 mm wide on a page with 10 mm margins.

use serde_json::{Value, json};

use crate::Session;
use crate::error::{Result, internal};
use crate::stencil::Units;
use crate::stencil::swimlane::XF_BAND_MM;

/// A variant of a template: what `template.list` says of it and what `file.new {variant}` takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemplateVariant {
    pub id: &'static str,
    pub name: &'static str,
}

/// The cross-functional flowchart's, in the order File > New shows them. **The first is the template's own drawing**, the one `file.new` makes with no `variant`.
pub const CROSS_FUNCTIONAL_VARIANTS: [TemplateVariant; 4] = [
    TemplateVariant { id: "cross_functional", name: "Cross-Functional Flowchart" },
    TemplateVariant { id: "horizontal", name: "Horizontal Cross-Functional Flowchart" },
    TemplateVariant { id: "shared_process", name: "Shared Process Cross-Functional Flowchart" },
    TemplateVariant { id: "vertical", name: "Vertical Cross-Functional Flowchart" },
];

/// The variants of the built-in template `id`: none for a template that has none.
pub fn variants_of(id: &str) -> &'static [TemplateVariant] {
    if id == "cross_functional_flowchart" { &CROSS_FUNCTIONAL_VARIANTS } else { &[] }
}

/// Where a variant's structure lies, in paper inches: the frame's left edge from the page's left edge and its top edge from the page's bottom edge, the height of its heading, the
/// width of the band of its separator's title, and every lane's length and thickness.
#[derive(Clone, Copy, Debug)]
struct Size {
    left: f64,
    top: f64,
    heading: f64,
    band: f64,
    length: f64,
    thickness: f64,
}

const fn mm(n: f64) -> f64 {
    n / 25.4
}

/// Horizontal lanes in US units (read: Shared Process, three lanes 10.5 by 1.25 inches in a frame 10.5 by 4.5 centred at 5.5, 6).
const HORIZONTAL_US: Size = Size { left: 0.25, top: 8.25, heading: 0.5, band: 0.25, length: 10.5, thickness: 1.25 };
/// Horizontal lanes in metric units (read: Horizontal, three lanes 277 by 30 mm in a frame 277 by 105 centred at 148.5, 147.5, its heading 10 mm).
const HORIZONTAL_METRIC: Size = Size { left: mm(10.0), top: mm(200.0), heading: mm(10.0), band: mm(5.0), length: mm(277.0), thickness: mm(30.0) };
/// Vertical lanes in US units (read: four lanes 1.5 wide and 7.5 tall in a frame 6.25 by 8 centred at 3.375, 4.245).
const VERTICAL_US: Size = Size { left: 0.25, top: 8.245, heading: 0.5, band: 0.25, length: 7.5, thickness: 1.5 };
/// Vertical lanes in metric units (not read: ours).
const VERTICAL_METRIC: Size = Size { left: mm(10.0), top: mm(200.0), heading: mm(10.0), band: mm(5.0), length: mm(180.0), thickness: mm(40.0) };

/// A shape of a sample: a master of Basic Flowchart Shapes, its words, its lane (from the first), its place along the lanes (from 0), and whether it lies across its lane and the
/// next, a step two lanes share.
#[derive(Clone, Copy, Debug)]
struct Step {
    master: &'static str,
    text: &'static str,
    lane: u32,
    at: u32,
    shared: bool,
}

const fn step(master: &'static str, text: &'static str, lane: u32, at: u32) -> Step {
    Step { master, text, lane, at, shared: false }
}

/// A side of a shape of a sample: where a connector leaves it or reaches it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    Left,
    Right,
    Top,
    Bottom,
}

/// A connector of a sample: the shape it leaves and the side, the shape it reaches and the side, and its words. The two numbers are places in `steps`.
type Link = (usize, At, usize, At, &'static str);

/// The number of the connection point in the middle of `side` of a shape of `master`, in the order the master holds its four (M7 of each master).
fn point(master: &str, side: At) -> usize {
    use At::{Bottom, Left, Right, Top};
    let order = match master {
        "process" => [Left, Right, Bottom, Top],
        "terminator" => [Bottom, Top, Left, Right],
        _ => [Left, Right, Top, Bottom],
    };
    order.iter().position(|held| *held == side).unwrap_or(0)
}

/// A sample flowchart on its lanes: whether the lanes lie across the page, the structure's title, the separator's, the lanes' titles, the shapes, and the connectors between them.
/// The shapes stand and the connectors leave them so that no connector crosses a shape.
#[derive(Clone, Copy, Debug)]
struct Sample {
    horizontal: bool,
    title: &'static str,
    phase: &'static str,
    lanes: &'static [&'static str],
    steps: &'static [Step],
    links: &'static [Link],
}

const HORIZONTAL: Sample = Sample {
    horizontal: true,
    title: "Support request",
    phase: "Handling",
    lanes: &["Customer", "Service desk", "Specialist"],
    steps: &[
        step("terminator", "Report a problem", 0, 0),
        step("process", "Log the request", 1, 0),
        step("decision", "Known fix?", 1, 1),
        step("process", "Send the fix", 1, 2),
        step("process", "Find the cause", 2, 1),
        step("terminator", "Problem solved", 0, 2),
    ],
    links: &[
        (0, At::Bottom, 1, At::Top, ""),
        (1, At::Right, 2, At::Left, ""),
        (2, At::Right, 3, At::Left, "Yes"),
        (2, At::Bottom, 4, At::Top, "No"),
        (4, At::Right, 3, At::Bottom, ""),
        (3, At::Top, 5, At::Bottom, ""),
    ],
};

const SHARED_PROCESS: Sample = Sample {
    horizontal: true,
    title: "New product",
    phase: "Delivery",
    lanes: &["Sales", "Design", "Production"],
    steps: &[
        step("terminator", "Order received", 0, 0),
        step("process", "Note the needs", 0, 1),
        Step { master: "process", text: "Agree the design", lane: 0, at: 2, shared: true },
        step("decision", "Design approved?", 1, 3),
        step("process", "List the changes", 0, 3),
        step("process", "Build the product", 2, 3),
        step("document", "Delivery note", 2, 4),
        step("terminator", "Order delivered", 0, 4),
    ],
    links: &[
        (0, At::Right, 1, At::Left, ""),
        (1, At::Right, 2, At::Left, ""),
        (2, At::Right, 3, At::Left, ""),
        (3, At::Top, 4, At::Bottom, "No"),
        (4, At::Left, 2, At::Top, ""),
        (3, At::Bottom, 5, At::Top, "Yes"),
        (5, At::Right, 6, At::Left, ""),
        (6, At::Top, 7, At::Bottom, ""),
    ],
};

const VERTICAL: Sample = Sample {
    horizontal: false,
    title: "Purchase request",
    phase: "Buying",
    lanes: &["Requester", "Manager", "Buyer", "Finance"],
    steps: &[
        step("terminator", "Item needed", 0, 0),
        step("process", "Write the request", 0, 1),
        step("process", "Check the request", 1, 1),
        step("decision", "Approved?", 1, 2),
        step("process", "Explain why not", 0, 2),
        step("process", "Get a quote", 2, 3),
        step("decision", "In budget?", 3, 3),
        step("process", "Ask for a lower price", 2, 2),
        step("process", "Place the order", 2, 4),
        step("process", "Pay the supplier", 3, 5),
        step("terminator", "Request closed", 0, 6),
    ],
    links: &[
        (0, At::Bottom, 1, At::Top, ""),
        (1, At::Right, 2, At::Left, ""),
        (2, At::Bottom, 3, At::Top, ""),
        (3, At::Left, 4, At::Right, "No"),
        (3, At::Bottom, 5, At::Left, "Yes"),
        (5, At::Right, 6, At::Left, ""),
        (6, At::Top, 7, At::Right, "No"),
        (7, At::Bottom, 5, At::Top, ""),
        (6, At::Bottom, 8, At::Right, "Yes"),
        (8, At::Bottom, 9, At::Left, ""),
        (9, At::Bottom, 10, At::Right, ""),
        (4, At::Bottom, 10, At::Top, ""),
    ],
};

/// The sample and the sizes of the variant `variant` in `units`; `None` for the template's own drawing and for an id of no variant.
fn layout(variant: &str, units: Units) -> Option<(Sample, Size)> {
    let metric = units == Units::Metric;
    match variant {
        "horizontal" => Some((HORIZONTAL, if metric { HORIZONTAL_METRIC } else { HORIZONTAL_US })),
        "shared_process" => Some((SHARED_PROCESS, if metric { HORIZONTAL_METRIC } else { HORIZONTAL_US })),
        "vertical" => Some((VERTICAL, if metric { VERTICAL_METRIC } else { VERTICAL_US })),
        _ => None,
    }
}

/// A sample shape's width and height in paper inches, `along` being the room each place along the lanes has.
fn size_of(shape: &Step, sample: &Sample, size: &Size, along: f64) -> (f64, f64) {
    let (width, height) = if sample.horizontal {
        ((along * 0.8).min(1.2), (size.thickness * 0.6).min(0.75))
    } else {
        ((size.thickness * 0.75).min(1.2), (along * 0.7).min(0.6))
    };
    let height = match shape.master {
        "terminator" => height * 0.65,
        "decision" => height * 1.2,
        _ => height,
    };
    // A shared step reaches from its lane well into the next.
    if shape.shared { (width, size.thickness * 1.4) } else { (width, height) }
}

/// The whole number under `key` of a command's answer.
fn id_of(cmd: &str, answer: &Value, key: &str) -> Result<u64> {
    answer.get(key).and_then(Value::as_u64).ok_or_else(|| internal(cmd, format!("a step of the sample answered no `{key}`")))
}

/// Draws the variant `variant` on the first page of the empty drawing `drawing` holds: the lanes with their separator, the sample's shapes in them and the connectors between them.
/// `cmd` names the command in an error.
pub(crate) fn draw(cmd: &str, drawing: &mut Session, variant: &str, units: Units) -> Result<()> {
    let (sample, size) = layout(variant, units).ok_or_else(|| internal(cmd, "a variant with no layout"))?;
    let page =
        drawing.document().and_then(|d| d.first_foreground_page()).map(|p| p.id).ok_or_else(|| internal(cmd, "a new drawing without a page"))?;
    // Where the first lane's top left corner is: under the frame's heading, and past the separator's band.
    let (x, y) = if sample.horizontal { (size.left, size.top - size.heading - size.band) } else { (size.left + size.band, size.top - size.heading) };
    let made = drawing.execute(
        "swimlane.create",
        &json!({
            "page": page, "orientation": if sample.horizontal { "horizontal" } else { "vertical" }, "labels": sample.lanes, "phases": 1, "phase_label": sample.phase,
            "x": x, "y": y, "length": size.length, "thickness": size.thickness, "phase_band": size.band,
            // The frame is as wide as the census read it: Style No Fill 2 is No Fill 1 without the edge band, which would lie outside the lanes.
            "style": "no-fill-2",
        }),
    )?;
    let frame = id_of(cmd, &made, "frame")?;
    drawing.execute("shape.set_text", &json!({"page": page, "id": frame, "text": sample.title}))?;
    // A lane's title strip takes the start of its length.
    let strip = mm(XF_BAND_MM);
    let places = sample.steps.iter().map(|s| s.at.saturating_add(1)).max().unwrap_or(1);
    let along = (size.length - strip) / f64::from(places.max(1));
    let mut ids = Vec::with_capacity(sample.steps.len());
    for shape in sample.steps {
        let across = size.thickness * (f64::from(shape.lane) + if shape.shared { 1.0 } else { 0.5 });
        let down = strip + along * (f64::from(shape.at) + 0.5);
        let (cx, cy) = if sample.horizontal { (x + down, y - across) } else { (x + across, y - down) };
        let dropped = drawing.execute("shape.drop", &json!({"page": page, "master": shape.master, "stencil": "flowchart", "x": cx, "y": cy}))?;
        let id = id_of(cmd, &dropped, "id")?;
        let (width, height) = size_of(shape, &sample, &size, along);
        drawing.execute("shape.size", &json!({"page": page, "ids": [id], "width": width, "height": height}))?;
        drawing.execute("shape.set_text", &json!({"page": page, "id": id, "text": shape.text}))?;
        ids.push(id);
    }
    for &(from, leaves, to, reaches, words) in sample.links {
        let end = |n: usize, side: At| Some(json!({"id": ids.get(n)?, "point": point(sample.steps.get(n)?.master, side)}));
        let (Some(from), Some(to)) = (end(from, leaves), end(to, reaches)) else {
            return Err(internal(cmd, "a connector of the sample names no shape"));
        };
        let joined = drawing.execute("connector.add", &json!({"page": page, "from": from, "to": to, "context": "tool"}))?;
        if !words.is_empty() {
            let id = id_of(cmd, &joined, "id")?;
            drawing.execute("shape.set_text", &json!({"page": page, "id": id, "text": words}))?;
        }
    }
    Ok(())
}
