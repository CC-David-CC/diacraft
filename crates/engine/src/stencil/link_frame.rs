//! The one-dimensional masters whose drop differs from the one a master's family builds: their `Width` and `Height` hold something else than a length and
//! a 0, or their ends lie another way than level to the right. [`LINKS`] is the one table of them, and the master's shape takes its row's frame from it ([`apply`]). A drop gives the instance what
//! the row needs besides (`draw/shapes.rs`).
//!
//! * **The run** ([`Frame::Run`]): `Width` and `Height` are the run of the ends, signed (`GUARD(EndX-BeginX)`, `GUARD(EndY-BeginY)`), and the shape does not turn. This is the frame the Connectors
//!   stencil's drawn links already hold (`extras/plan.rs`). A routed instance holds no frame cell of its own and reads the master's.
//! * **A thickness** ([`Frame::Thick`]): the Connector tool's frame, turned along the line, with a height of its own in place of 0.
//! * **Level** ([`Frame::Level`]): `Width` is the signed run across, `Height` a thickness, and the shape does not turn.
//! * **Raised** ([`Frame::Raised`]): a figure drawn along its line, turned with it, with a height of its own. Its pin stays on the line of its ends, so it draws where it drew.
//! * **Turned ends** ([`Frame::Aimed`]): the frame the master has, its ends laid another way, their distance kept.
//! * **A drawn run** ([`Frame::Drawn`]): the frame of the run, for a figure whose family draws it in that box from its begin ([`on_line`] lays a mark along the line of the ends).
//! * **The rise** ([`Frame::Rise`]): `Width` is a length of its own, which follows the page's drop scale, `Height` is the signed rise of the ends (`GUARD(EndY-BeginY)`), and the shape does
//!   not turn: the upright lines of a constant width.
//!
//! A line the Connector tool makes, and a master not listed here, keep the frame they had. A master listed here writes a new identity ([`super::meta`]).

use diacraft_doc::{Cell, CellAddr, CellName, RowKey, Shape, Sheet, Value};

use super::family_general::figure;
use super::{MasterSpec, length_formula, number_text, put};
use crate::draw::drop_scale::exact_length;
use crate::stencil::maths::SameMaths;

const MM_PER_INCH: f64 = 25.4;

/// What the size cells of a link hold, or what changes of the master's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Frame {
    /// `Width` and `Height` are the run of the ends, and the shape does not turn.
    Run,
    /// The Connector tool's frame, with this height in millimetres.
    Thick(f64),
    /// `Width` is the run of the ends across, `Height` this many millimetres, and the shape does not turn.
    Level(f64),
    /// A figure along its line, this many millimetres high, its pin on the line of its ends.
    Raised(f64),
    /// The master's own frame; only the direction of its ends is the row's.
    Aimed,
    /// `Width` and `Height` are the run of the ends, the shape does not turn, and the master's family drew the figure for that box.
    Drawn,
    /// `Width` is this many millimetres, `Height` the signed rise of the ends, and the shape does not turn.
    Rise(f64),
}

/// One row of [`LINKS`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Link {
    pub(crate) frame: Frame,
    /// The run of the ends the master drops with, across and up, in millimetres; for [`Frame::Aimed`] only its direction. `None` where the master's family writes the ends itself.
    run_mm: Option<(f64, f64)>,
}

const fn run(across: f64, up: f64) -> Link {
    Link { frame: Frame::Run, run_mm: Some((across, up)) }
}

const fn aimed(across: f64, up: f64) -> Link {
    Link { frame: Frame::Aimed, run_mm: Some((across, up)) }
}

const fn thick(mm: f64) -> Link {
    Link { frame: Frame::Thick(mm), run_mm: None }
}

const fn raised(mm: f64) -> Link {
    Link { frame: Frame::Raised(mm), run_mm: None }
}

/// The run frame of a master whose family writes its ends.
const HELD: Link = Link { frame: Frame::Run, run_mm: None };

/// The run frame of a figure whose family writes its ends and draws it in the run's box.
const DRAWN: Link = Link { frame: Frame::Drawn, run_mm: None };

/// The run of a slanted line of the process engineering and 3-D workflow stencils: 30 mm to the right and 30 mm down.
const SLANT: Link = run(30.0, -30.0);

/// A flow or a message: the Connector tool's frame, 5 mm high.
const FLOW: Link = thick(5.0);

/// A reply message, which runs leftwards: level, 5 mm high.
const REPLY: Link = Link { frame: Frame::Level(5.0), run_mm: None };

/// A category line of the entity relationship and object-relational stencils: 5 mm wide, over the ends its family writes.
const CATEGORY: Link = Link { frame: Frame::Rise(5.0), run_mm: None };

/// `(master id, what its frame holds)`, **in the order of the ids** ([`of`] searches it).
pub(crate) const LINKS: &[(&str, Link)] = &[
    ("annotations.break-line", raised(10.0)),
    ("annotations.circle-callout", DRAWN),
    ("annotations.reference-callout-1", DRAWN),
    ("annotations.reference-plane-1", raised(5.0)),
    ("annotations.reference-plane-2", raised(5.0)),
    ("annotations.reference-plane-site", raised(5.0)),
    ("annotations.section-1", raised(10.0)),
    ("annotations.section-2", raised(5.0)),
    ("annotations.section-3", raised(10.0)),
    ("bpmn.association", FLOW),
    ("bpmn.message-flow", FLOW),
    ("bpmn.sequence-flow", FLOW),
    ("brainstorming.association-line", run(13.295, -15.875)),
    ("brainstorming.dynamic-connector", run(13.295, -15.875)),
    ("charting.column-header", raised(25.0)),
    ("charting.graph-line", raised(1.5)),
    ("charting.graph-scale", raised(5.0)),
    ("chen.link", HELD),
    ("computers-3d.dynamic-connector", run(25.3993, -25.3993)),
    ("computers.dynamic-connector", run(26.0003, -26.0003)),
    ("conceptual-web-site.dynamic-connector", run(25.4, -25.4)),
    ("connectors.dynamic-connector", HELD),
    ("crime-scene-indoor.callout", aimed(-8.8838, -8.579)),
    ("crime-scene-outdoor.callout", aimed(-11.4862, -10.1979)),
    ("crows-foot.relationship", HELD),
    ("cubicles.panel", aimed(0.0, 12.18)),
    ("data-flow.center-to-center-1", thick(20.0)),
    ("data-flow.center-to-center-2", thick(20.0)),
    ("data-flow.dynamic-connector", HELD),
    ("data-flow.loop-on-center", FLOW),
    ("data-flow.loop-on-center-2", FLOW),
    ("data-flow.object-callout", HELD),
    ("detailed-network-3d.dynamic-connector", run(25.3993, -25.3993)),
    ("dimensioning-engineering.aligned-even", raised(7.0)),
    ("dimensioning-engineering.aligned-out-even", raised(7.0)),
    ("dimensioning-engineering.arc-radius", DRAWN),
    ("dimensioning-engineering.diameter", DRAWN),
    ("dimensioning-engineering.diameter-outside", DRAWN),
    ("dimensioning-engineering.radius", DRAWN),
    ("dimensioning-engineering.radius-outside", DRAWN),
    ("dimensioning-engineering.vertical", raised(7.0)),
    ("dimensioning-engineering.vertical-baseline", raised(7.0)),
    ("dimensioning-engineering.vertical-outside", raised(7.0)),
    ("drawing-tools.diagonal-rectangle", DRAWN),
    ("drill-down.pivot-connector", run(30.0, -30.0)),
    ("ee-transmission-paths-classic.2-line-bus-elbow", DRAWN),
    ("ee-transmission-paths-classic.4-line-bus-elbow", DRAWN),
    ("ee-transmission-paths-classic.elbow-bus-1", DRAWN),
    ("ee-transmission-paths-classic.elbow-bus-2", DRAWN),
    ("electrical-telecom.ground", aimed(0.0, 10.0)),
    ("enterprise-application.communication-link", run(25.4, -25.4)),
    ("entity-relationship.category-to-child", CATEGORY),
    ("entity-relationship.dynamic-connector", HELD),
    ("entity-relationship.parent-to-category", CATEGORY),
    ("entity-relationship.relationship", HELD),
    ("gane-sarson.data-flow", HELD),
    ("gantt.dynamic-connector", run(30.0, -30.0)),
    ("hvac-controls-equipment.duct-extension", aimed(0.0, 25.0)),
    ("hvac-controls-equipment.return-duct", aimed(0.0, 25.0)),
    ("hvac-controls-equipment.side-to-bottom-pipe", aimed(14.9977, -14.9977)),
    ("hvac-controls-equipment.side-to-side-pipe", aimed(14.9977, -14.9977)),
    ("hvac-controls-equipment.supply-duct", aimed(0.0, -25.0)),
    ("hvac-controls-equipment.top-to-bottom-pipe", aimed(14.9977, -14.9977)),
    ("hvac-controls-equipment.valve", aimed(0.0, -15.0)),
    ("hvac-controls.actuator", aimed(0.0, -5.0)),
    ("hvac-controls.connection-line", aimed(7.5093, 12.4975)),
    ("hvac-controls.i-o-point", aimed(0.0, 25.0)),
    ("hvac-controls.wire-note", aimed(9.9985, 9.9985)),
    ("hvac-ductwork.flexible-duct", aimed(16.0018, 16.0018)),
    ("idef0.idef0-connector", HELD),
    ("idef1x.relationship", HELD),
    ("irrigation.drip-line", aimed(-30.0, 0.0)),
    ("ldap.directory-connector", Link { frame: Frame::Rise(5.0), run_mm: Some((4.006356, -8.998423)) }),
    ("marketing.dynamic-connector", run(30.0, -30.0)),
    ("me-gdt.datum-targets", DRAWN),
    ("network-3d.dynamic-connector", run(25.3993, -25.3993)),
    ("network-locations-3d.dynamic-connector", run(25.3993, -25.3993)),
    ("network-symbols-3d.dynamic-connector", run(25.3993, -25.3993)),
    ("network.dynamic-connector", run(26.0003, -26.0003)),
    ("object-relational.category-to-child", CATEGORY),
    ("object-relational.dynamic-connector", HELD),
    ("object-relational.parent-to-category", CATEGORY),
    ("object-relational.relationship", HELD),
    ("orgchart-raised.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart-raised.dotted-line-report", run(46.0, -46.0)),
    ("orgchart-raised.dynamic-connector", run(26.0, -26.0)),
    ("orgchart-round.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart-round.dotted-line-report", run(46.0, -46.0)),
    ("orgchart-round.dynamic-connector", run(26.0, -26.0)),
    ("orgchart-shaded.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart-shaded.dotted-line-report", run(46.0, -46.0)),
    ("orgchart-shaded.dynamic-connector", run(26.0, -26.0)),
    ("orgchart-side-bar.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart-side-bar.dotted-line-report", run(46.0, -46.0)),
    ("orgchart-side-bar.dynamic-connector", run(26.0, -26.0)),
    ("orgchart-spacious.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart-spacious.dotted-line-report", run(46.0, -46.0)),
    ("orgchart-spacious.dynamic-connector", run(26.0, -26.0)),
    ("orgchart-split.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart-split.dotted-line-report", run(46.0, -46.0)),
    ("orgchart-split.dynamic-connector", run(26.0, -26.0)),
    ("orgchart-stack.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart-stack.dotted-line-report", run(46.0, -46.0)),
    ("orgchart-stack.dynamic-connector", run(26.0, -26.0)),
    ("orgchart-tab.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart-tab.dotted-line-report", run(46.0, -46.0)),
    ("orgchart-tab.dynamic-connector", run(26.0, -26.0)),
    ("orgchart-underline.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart-underline.dotted-line-report", run(46.0, -46.0)),
    ("orgchart-underline.dynamic-connector", run(26.0, -26.0)),
    ("orgchart.direct-additional-manager", run(46.0, -46.0)),
    ("orgchart.dotted-line-report", run(46.0, -46.0)),
    ("orgchart.dynamic-connector", run(26.0, -26.0)),
    ("parking-roads.end-island-1", aimed(0.0, -9.75)),
    ("parking-roads.end-island-2", aimed(0.0, 19.33)),
    ("parking-roads.wrap-around-island", aimed(-21.77, 0.0)),
    ("pe-instruments.capillary-tube", SLANT),
    ("pe-instruments.data", SLANT),
    ("pe-instruments.electric", SLANT),
    ("pe-instruments.electric-2", SLANT),
    ("pe-instruments.electric-3", SLANT),
    ("pe-instruments.electric-binary", SLANT),
    ("pe-instruments.electric-binary-2", SLANT),
    ("pe-instruments.electromagnetic", SLANT),
    ("pe-instruments.electromagnetic-2", SLANT),
    ("pe-instruments.heat-trace", SLANT),
    ("pe-instruments.heated-cooled", SLANT),
    ("pe-instruments.hydraulic", SLANT),
    ("pe-instruments.hydraulic-2", SLANT),
    ("pe-instruments.mechanical", SLANT),
    ("pe-instruments.mechanical-2", SLANT),
    ("pe-instruments.pneumatic", SLANT),
    ("pe-instruments.pneumatic-2", SLANT),
    ("pe-instruments.pneumatic-binary", SLANT),
    ("pe-instruments.signal", SLANT),
    ("pe-pipelines.major-pipeline", SLANT),
    ("pe-pipelines.major-pipeline-l", SLANT),
    ("pe-pipelines.major-pipeline-r", SLANT),
    ("pe-pipelines.minor-pipeline", SLANT),
    ("pe-pipelines.minor-pipeline-l", SLANT),
    ("pe-pipelines.minor-pipeline-r", SLANT),
    ("pert.dynamic-connector", run(30.0, -30.0)),
    ("pipes-1.access-points", aimed(0.0, -4.0)),
    ("pipes-1.vibratory-device", aimed(0.0, 20.0)),
    ("pipes-2.bell-mouth", aimed(0.0, -20.0)),
    ("pipes-2.bursting-disc", aimed(0.0, 20.0)),
    ("pipes-2.exhaust-head", aimed(0.0, 20.0)),
    ("pipes-2.flame-arrester", aimed(0.0, -20.0)),
    ("pipes-2.tundish", aimed(0.0, 20.0)),
    ("planting.plant-callout", aimed(18.2864, 12.1955)),
    ("plumbing.heating-cooling-coil", aimed(0.0, -5.0)),
    ("process-improvement.dynamic-connector", run(25.4, -25.4)),
    ("rack-servers-3d.dynamic-connector", run(25.3993, -25.3993)),
    ("servers-3d.dynamic-connector", run(25.3993, -25.3993)),
    ("timeline.dynamic-connector", run(26.0, -26.0)),
    ("tqm.dynamic-connector", run(30.0, -30.0)),
    ("uml-class.aggregation", HELD),
    ("uml-class.association", HELD),
    ("uml-class.composition", HELD),
    ("uml-class.dependency", HELD),
    ("uml-class.directed-association", HELD),
    ("uml-class.generalization", HELD),
    ("uml-class.realization", HELD),
    ("uml-communication.message", FLOW),
    ("uml-communication.return-message", REPLY),
    ("uml-component.aggregation", HELD),
    ("uml-component.association", HELD),
    ("uml-component.composition", HELD),
    ("uml-component.dependency", HELD),
    ("uml-component.directed-association", HELD),
    ("uml-database.relationship", HELD),
    ("uml-deployment.aggregation", HELD),
    ("uml-deployment.association", HELD),
    ("uml-deployment.composition", HELD),
    ("uml-deployment.dependency", HELD),
    ("uml-deployment.deploy", FLOW),
    ("uml-deployment.directed-association", HELD),
    ("uml-deployment.manifest", FLOW),
    ("uml-sequence.async-message", FLOW),
    ("uml-sequence.message", FLOW),
    ("uml-sequence.reply-message", REPLY),
    ("uml-usecase.association", FLOW),
    ("uml-usecase.dependency", FLOW),
    ("uml-usecase.extend", FLOW),
    ("uml-usecase.generalization", FLOW),
    ("uml-usecase.include", FLOW),
    ("value-stream.pull-arrow-2", DRAWN),
    ("value-stream.pull-arrow-3", DRAWN),
    ("value-stream.pull-arrow-4", DRAWN),
    ("walls-doors-windows.callout", aimed(10.0119, 19.9933)),
    ("web-site-map.dynamic-connector", run(25.4, -25.4)),
    ("work-flow-diagram.dynamic-connector", run(30.0, -30.0)),
    ("workflow-departments-3d.dynamic-connector", SLANT),
    ("workflow-objects-3d.dynamic-connector", SLANT),
    ("workflow-steps-3d.dynamic-connector", SLANT),
];

/// The row of the master `id`.
pub(crate) fn of(id: &str) -> Option<Link> {
    LINKS.binary_search_by_key(&id, |(held, _)| held).ok().and_then(|at| LINKS.get(at)).map(|(_, link)| *link)
}

/// Whether the master `id` draws itself in the box of its run.
pub(crate) fn drawn(id: &str) -> bool {
    of(id).is_some_and(|link| link.frame == Frame::Drawn)
}

/// The length of the line of a drawn run, as a formula of its box.
pub(crate) const LONG: &str = "SQRT(Width^2+Height^2)";

/// The place `along` the line of a drawn run from its begin and `across` to the left of it, as formulas of the run's box: its x and its y.
pub(crate) fn on_line(along: &str, across: &str) -> (String, String) {
    const TURN: &str = "ATAN2(Height,Width)";
    if across == "0" {
        return (format!("({along})*COS({TURN})"), format!("({along})*SIN({TURN})"));
    }
    (format!("({along})*COS({TURN})-({across})*SIN({TURN})"), format!("({along})*SIN({TURN})+({across})*COS({TURN})"))
}

/// The number the cell `name` of the sheet holds, 0 where it holds none.
fn number(sheet: &Sheet, name: &str) -> f64 {
    sheet.cells.get(&CellName::new(name)).and_then(|cell| cell.value.as_ref()?.number()).filter(|n| n.is_finite()).unwrap_or(0.0)
}

/// Whether the cell `name` of the sheet has a formula that starts with `with`.
fn reads(sheet: &Sheet, name: &str, with: &str) -> bool {
    sheet.cells.get(&CellName::new(name)).and_then(|cell| cell.formula.text()).is_some_and(|formula| formula.starts_with(with))
}

/// Whether the text block is as wide as the shape or a share of that: `Width` or `Width*..`, as the build and the families write it. A family that gave a block a size of its own keeps it.
fn follows_width(sheet: &Sheet) -> bool {
    sheet
        .cells
        .get(&CellName::new("TxtWidth"))
        .and_then(|cell| cell.formula.text())
        .is_some_and(|formula| formula == "Width" || formula.starts_with("Width*"))
}

/// A cell with no unit of length holding `text`.
fn zero() -> Cell {
    Cell::constant(Value::from_text("0")).with_unit("IN")
}

/// Gives the shape of the master `spec` the ends and the frame of its row, after its family's own work. A master with no row is left as it is. → whether the master's formulas are to be
/// worked out again, since what the family wrote beside them read the frame it had.
pub(super) fn apply(spec: &MasterSpec, shape: &mut Shape) -> bool {
    let Some(link) = of(spec.id) else { return false };
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    if let Some((across, up)) = link.run_mm {
        aim(sheet, link.frame, (across / MM_PER_INCH, up / MM_PER_INCH));
    }
    let (begin, end) = ((number(sheet, "BeginX"), number(sheet, "BeginY")), (number(sheet, "EndX"), number(sheet, "EndY")));
    // Where the line runs in the master's own box: the second row of a routed master's one path ends there.
    let (from_y, to_y) = match link.frame {
        Frame::Aimed => return true,
        Frame::Drawn => {
            for (name, cell) in run_cells(begin, end) {
                put(&mut sheet.cells, name, cell);
            }
            // A frame the family wrote along the ends turned the shape.
            put(&mut sheet.cells, "Angle", Cell::constant(Value::from_text("0")));
            // The whole box holds the words only while both sides of the run are positive.
            let (across, up) = (end.0 - begin.0, end.1 - begin.1);
            if (across <= 0.0 || up <= 0.0) && follows_width(sheet) {
                for (name, cell) in run_text_size(across.same_hypot(up)) {
                    put(&mut sheet.cells, name, cell);
                }
            }
            return true;
        }
        Frame::Raised(mm) => {
            raise(sheet, begin, end, mm / MM_PER_INCH);
            return true;
        }
        Frame::Rise(wide_mm) => {
            // The frame writes the numbers of its cells itself, so the master's formulas are not worked out again.
            rise(sheet, begin, end, wide_mm);
            return false;
        }
        Frame::Run => {
            for (name, cell) in run_cells(begin, end) {
                put(&mut sheet.cells, name, cell);
            }
            // A text block a share of a signed width would be of a negative size, and of no width on an upright run.
            if follows_width(sheet) {
                for (name, cell) in run_text_size((end.0 - begin.0).same_hypot(end.1 - begin.1)) {
                    put(&mut sheet.cells, name, cell);
                }
            }
            (zero(), length_formula("Height", end.1 - begin.1))
        }
        Frame::Thick(mm) => thicken(sheet, mm / MM_PER_INCH),
        Frame::Level(mm) => {
            let middle = thicken(sheet, mm / MM_PER_INCH);
            for (name, cell) in level_cells(begin, end) {
                put(&mut sheet.cells, name, cell);
            }
            if follows_width(sheet) {
                put(&mut sheet.cells, "TxtWidth", length_formula("ABS(Width)", (end.0 - begin.0).abs()));
            }
            middle
        }
    };
    for (row, y) in [(1, from_y), (2, to_y)] {
        let addr = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), "Y");
        // The row is there, so the write makes no place and is not refused; a family that drew another path keeps it.
        if matches!(sheet.lookup(&addr), diacraft_doc::Lookup::Found(_)) && sheet.set_cell(&addr, y).is_err() {
            break;
        }
    }
    true
}

/// Writes the ends of a row, `run` in inches: from the origin, or, for a master whose ends are only turned, from its begin and at the distance its ends are apart.
fn aim(sheet: &mut Sheet, frame: Frame, run: (f64, f64)) {
    let (begin, run) = if frame == Frame::Aimed {
        let begin = (number(sheet, "BeginX"), number(sheet, "BeginY"));
        let long = (number(sheet, "EndX") - begin.0).same_hypot(number(sheet, "EndY") - begin.1);
        let wanted = run.0.same_hypot(run.1);
        if wanted <= 0.0 {
            return;
        }
        (begin, (run.0 / wanted * long, run.1 / wanted * long))
    } else {
        ((0.0, 0.0), run)
    };
    for (name, inches) in [("BeginX", begin.0), ("BeginY", begin.1), ("EndX", begin.0 + run.0), ("EndY", begin.1 + run.1)] {
        put(&mut sheet.cells, name, exact_length(inches));
    }
}

/// Gives the shape the height `height`, its ends half way up it: where the line runs in the box.
fn thicken(sheet: &mut Sheet, height: f64) -> (Cell, Cell) {
    put(&mut sheet.cells, "Height", exact_length(height));
    for name in ["BeginY", "EndY"] {
        put(&mut sheet.cells, name, exact_length(height / 2.0));
    }
    let middle = length_formula("Height*0.5", height / 2.0);
    (middle.clone(), middle)
}

/// A figure's own frame along its ends, `height` high with its pin on the line of them (`LocPinY` 0): what it draws at a height of 0 it draws here too.
fn raise(sheet: &mut Sheet, begin: (f64, f64), end: (f64, f64), height: f64) {
    let (across, up) = (end.0 - begin.0, end.1 - begin.1);
    let angle = Cell::with_formula("GUARD(ATAN2(EndY-BeginY,EndX-BeginX))", Some(Value::from_text(&number_text(up.same_atan2(across)))));
    for (name, cell) in [
        ("PinX", length_formula("GUARD((BeginX+EndX)/2)", (begin.0 + end.0) / 2.0)),
        ("PinY", length_formula("GUARD((BeginY+EndY)/2)", (begin.1 + end.1) / 2.0)),
        ("Width", length_formula("GUARD(SQRT((EndX-BeginX)^2+(EndY-BeginY)^2))", across.same_hypot(up))),
        ("Height", exact_length(height)),
        ("LocPinX", length_formula("Width*0.5", across.same_hypot(up) / 2.0)),
        ("LocPinY", zero()),
        ("Angle", angle),
    ] {
        put(&mut sheet.cells, name, cell);
    }
    // A text block placed at a share of the height stays on the line.
    if reads(sheet, "TxtPinY", "Height*") {
        put(&mut sheet.cells, "TxtPinY", zero());
    }
}

/// The frame of [`Frame::Rise`]: the pin at the middle of the ends, `Width` of `wide_mm` on the master's paper, `Height` their signed rise, and the path from end to end across that box. A
/// text block that was a share of the width, as a connector's is, becomes as long as the line and of no height, in the middle of the box.
fn rise(sheet: &mut Sheet, begin: (f64, f64), end: (f64, f64), wide_mm: f64) {
    let (across, up, wide) = (end.0 - begin.0, end.1 - begin.1, wide_mm / MM_PER_INCH);
    let long = across.same_hypot(up);
    let shares_width = sheet.cells.get(&CellName::new("TxtWidth")).and_then(|cell| cell.formula.text()).is_some_and(|f| f.starts_with("Width*"));
    let [pin_x, pin_y, _, height, _, loc_y] = run_cells(begin, end);
    let width = length_formula(&format!("GUARD({})", figure::mm(wide_mm)), wide);
    for (name, cell) in [pin_x, pin_y, ("Width", width), height, ("LocPinX", length_formula("Width*0.5", wide / 2.0)), loc_y] {
        put(&mut sheet.cells, name, cell);
    }
    if shares_width {
        for (name, cell) in [
            ("TxtPinX", length_formula("Width*0.5", wide / 2.0)),
            ("TxtPinY", length_formula("Height*0.5", up / 2.0)),
            ("TxtWidth", length_formula("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", long)),
            ("TxtHeight", Cell::constant(Value::from_text("0")).with_unit("IN")),
            ("TxtLocPinX", length_formula("TxtWidth*0.5", long / 2.0)),
            ("TxtLocPinY", length_formula("TxtHeight*0.5", 0.0)),
        ] {
            put(&mut sheet.cells, name, cell);
        }
    }
    for (row, along, y) in [
        (1, "Width*0.5-(EndX-BeginX)/2", Cell::constant(Value::from_text("0")).with_unit("IN")),
        (2, "Width*0.5+(EndX-BeginX)/2", length_formula("Height", up)),
    ] {
        let side = if row == 1 { -across } else { across };
        for (column, cell) in [("X", length_formula(along, (wide + side) / 2.0)), ("Y", y)] {
            let addr = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), column);
            // The row is there, so the write makes no place and is not refused; a family that drew another path keeps it.
            if matches!(sheet.lookup(&addr), diacraft_doc::Lookup::Found(_)) && sheet.set_cell(&addr, cell).is_err() {
                return;
            }
        }
    }
}

/// The frame of the run of the ends: the pin at their middle, the size their signed run.
fn run_cells(begin: (f64, f64), end: (f64, f64)) -> [(&'static str, Cell); 6] {
    let up = end.1 - begin.1;
    let [pin_x, pin_y, width, local_x] = level_cells(begin, end);
    [pin_x, pin_y, width, ("Height", guarded("GUARD(EndY-BeginY)", up)), local_x, ("LocPinY", length_formula("Height*0.5", up / 2.0))]
}

/// What a frame that does not turn reads of its ends across: the pin at their middle, and the width their signed run.
fn level_cells(begin: (f64, f64), end: (f64, f64)) -> [(&'static str, Cell); 4] {
    let across = end.0 - begin.0;
    [
        ("PinX", length_formula("(BeginX+EndX)/2", (begin.0 + end.0) / 2.0)),
        ("PinY", length_formula("(BeginY+EndY)/2", (begin.1 + end.1) / 2.0)),
        ("Width", guarded("GUARD(EndX-BeginX)", across)),
        ("LocPinX", length_formula("Width*0.5", across / 2.0)),
    ]
}

/// A length that follows its formula alone.
fn guarded(formula: &str, value: f64) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(&number_text(value)))).with_unit("IN")
}

/// The text block of a link in the frame of its run: as long as the line and of no height, as a connector's is.
fn run_text_size(long: f64) -> [(&'static str, Cell); 2] {
    [("TxtWidth", length_formula("SQRT(Width^2+Height^2)", long)), ("TxtHeight", zero())]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stencil::find_master;

    #[test]
    fn the_table_is_in_the_order_of_the_ids_and_every_row_names_a_one_dimensional_master_of_its_kind() {
        assert!(LINKS.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted, no id twice");
        for &(id, link) in LINKS {
            assert_eq!(of(id), Some(link), "{id}");
            let master = find_master(id).unwrap_or_else(|| panic!("no master {id}"));
            assert!(master.is_connector(), "{id}: one-dimensional");
            match link.frame {
                // A drop gives these to a routed line.
                Frame::Thick(_) | Frame::Level(_) => assert!(!master.is_fixed_1d(), "{id}: routed"),
                // A figure draws these itself.
                Frame::Raised(_) | Frame::Aimed | Frame::Drawn => assert!(master.is_fixed_1d(), "{id}: a figure"),
                Frame::Run | Frame::Rise(_) => {}
            }
        }
        assert_eq!(of("rectangle"), None);
    }
}
