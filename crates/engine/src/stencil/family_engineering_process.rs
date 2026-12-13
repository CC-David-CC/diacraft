//! The family of the mechanical and process engineering stencils (`/`, checklist ENG16 to ENG31): the eight Mechanical Engineering
//! stencils (fluid power, fasteners, springs and bearings, welding symbols, geometric dimensioning and tolerancing) and the eight Process Engineering stencils of a P&ID (equipment,
//! heat exchangers, pumps, vessels, instruments, pipelines, valves and fittings, annotations), series 980 to 995, 526 masters. Every figure is DiaCraft's own drawing, written in the
//! family's drawing words (`kit.rs`) from the words of its spec (M18), and built by this family's finisher (`look.rs`); the observed facts are in each module's `facts.rs`, its
//! descriptors in its `masters.rs`, and what the catalogue knows of each master in `tables.rs`.
//!
//! * Our rule: the five cross-recess fasteners are named for their **type Z cross recess**, and the position transmitter is **Position transmitter (DC
//!   resistive)**; the reference's names, and every reference name whose spacing, spelling or abbreviation DiaCraft makes regular, are import keys and search words only
//!   ([`tables::ALIASES`]), so a drawing that names them finds DiaCraft's master and no listing shows them.
//! * Our rule: each stencil's default Quick Shapes are the masters the reference shows above its divider, in its order (none for Pipelines).
//! * Our rule: Equipment list, Pipeline list, Valve list and Instrument list are report masters: a drop runs the shape report of the class's shapes
//!   (`crate::report`) and places its table, and places no shape of its own.

use diacraft_doc::Shape;

use super::meta::Units;
use super::{MasterSpec, StencilSpec, names, tree};
use look::Eng;

pub(super) mod behave;
pub(super) mod kit;
pub(super) mod look;
pub(super) mod tables;
pub(super) mod valve_assembly {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod fluid_equipment {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod fluid_valves {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod fasteners_1 {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod fasteners_2 {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod springs_bearings {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod welding {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod gdt {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod equipment_general {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod heat_exchangers {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod pumps {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod vessels {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod instruments {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod pipelines {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod valves_fittings {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod annotations {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
#[cfg(test)]
mod tests;

static STENCILS: [StencilSpec; 16] = [
    StencilSpec::closed(
        "me-fluid-power-valve-assembly",
        names::in_table(&tables::STENCIL_NAMES, "me-fluid-power-valve-assembly"),
        &tree::MECHANICAL,
        &valve_assembly::masters::MASTERS,
    )
    .quick(&[
        "me-fluid-power-valve-assembly.2-position-2-3-4-port",
        "me-fluid-power-valve-assembly.2-position-5-port",
        "me-fluid-power-valve-assembly.3-position-2-3-4-port",
        "me-fluid-power-valve-assembly.3-position-5-port",
    ]),
    StencilSpec::closed(
        "me-fluid-power-equipment",
        names::in_table(&tables::STENCIL_NAMES, "me-fluid-power-equipment"),
        &tree::MECHANICAL,
        &fluid_equipment::masters::MASTERS,
    )
    .quick(&[
        "me-fluid-power-equipment.pump-motor-simple",
        "me-fluid-power-equipment.pump-motor-1",
        "me-fluid-power-equipment.pump-motor-2",
        "me-fluid-power-equipment.air-compressor",
    ]),
    StencilSpec::closed(
        "me-fluid-power-valves",
        names::in_table(&tables::STENCIL_NAMES, "me-fluid-power-valves"),
        &tree::MECHANICAL,
        &fluid_valves::masters::MASTERS,
    )
    .quick(&[
        "me-fluid-power-valves.2-2-valve",
        "me-fluid-power-valves.3-2-valve",
        "me-fluid-power-valves.4-2-valve",
        "me-fluid-power-valves.5-2-valve",
    ]),
    StencilSpec::closed(
        "me-fasteners-1",
        names::in_table(&tables::STENCIL_NAMES, "me-fasteners-1"),
        &tree::MECHANICAL,
        &fasteners_1::masters::MASTERS,
    )
    .quick(&["me-fasteners-1.square-head", "me-fasteners-1.square-head-top", "me-fasteners-1.square-nut", "me-fasteners-1.hex-head"]),
    StencilSpec::closed(
        "me-fasteners-2",
        names::in_table(&tables::STENCIL_NAMES, "me-fasteners-2"),
        &tree::MECHANICAL,
        &fasteners_2::masters::MASTERS,
    )
    .quick(&[
        "me-fasteners-2.square-head-set",
        "me-fasteners-2.square-set-top",
        "me-fasteners-2.round-head-rivet",
        "me-fasteners-2.slotted-head-set",
    ]),
    StencilSpec::closed(
        "me-springs-bearings",
        names::in_table(&tables::STENCIL_NAMES, "me-springs-bearings"),
        &tree::MECHANICAL,
        &springs_bearings::masters::MASTERS,
    )
    .quick(&["me-springs-bearings.general", "me-springs-bearings.deep-groove"]),
    StencilSpec::closed(
        "me-welding-symbols",
        names::in_table(&tables::STENCIL_NAMES, "me-welding-symbols"),
        &tree::MECHANICAL,
        &welding::masters::MASTERS,
    )
    .quick(&[
        "me-welding-symbols.spot",
        "me-welding-symbols.resistance-seam",
        "me-welding-symbols.slot-plug",
        "me-welding-symbols.stud",
        "me-welding-symbols.arrow",
        "me-welding-symbols.arrow-with-bend",
    ]),
    StencilSpec::closed("me-gdt", names::in_table(&tables::STENCIL_NAMES, "me-gdt"), &tree::MECHANICAL, &gdt::masters::MASTERS)
        .quick(&["me-gdt.datum-symbol", "me-gdt.datum-old"]),
    StencilSpec::closed(
        "pe-equipment-general",
        names::in_table(&tables::STENCIL_NAMES, "pe-equipment-general"),
        &tree::PROCESS,
        &equipment_general::masters::MASTERS,
    )
    .quick(&["pe-equipment-general.breaker", "pe-equipment-general.crusher", "pe-equipment-general.mixer", "pe-equipment-general.cyclone-1"]),
    StencilSpec::closed(
        "pe-heat-exchangers",
        names::in_table(&tables::STENCIL_NAMES, "pe-heat-exchangers"),
        &tree::PROCESS,
        &heat_exchangers::masters::MASTERS,
    )
    .quick(&[
        "pe-heat-exchangers.heat-exchanger-1",
        "pe-heat-exchangers.boiler",
        "pe-heat-exchangers.cooling-tower-1",
        "pe-heat-exchangers.condenser",
    ]),
    StencilSpec::closed("pe-pumps", names::in_table(&tables::STENCIL_NAMES, "pe-pumps"), &tree::PROCESS, &pumps::masters::MASTERS).quick(&[
        "pe-pumps.in-line-pump",
        "pe-pumps.centrifugal-pump",
        "pe-pumps.selectable-compressor-1",
        "pe-pumps.selectable-fan-1",
    ]),
    StencilSpec::closed("pe-vessels", names::in_table(&tables::STENCIL_NAMES, "pe-vessels"), &tree::PROCESS, &vessels::masters::MASTERS).quick(&[
        "pe-vessels.vessel",
        "pe-vessels.column",
        "pe-vessels.autoclave",
        "pe-vessels.tank",
    ]),
    StencilSpec::closed("pe-instruments", names::in_table(&tables::STENCIL_NAMES, "pe-instruments"), &tree::PROCESS, &instruments::masters::MASTERS)
        .quick(&["pe-instruments.indicator", "pe-instruments.indicator-2", "pe-instruments.pressure-gauges", "pe-instruments.thermometers"]),
    StencilSpec::closed("pe-pipelines", names::in_table(&tables::STENCIL_NAMES, "pe-pipelines"), &tree::PROCESS, &pipelines::masters::MASTERS)
        .quick(&[]),
    StencilSpec::closed(
        "pe-valves-fittings",
        names::in_table(&tables::STENCIL_NAMES, "pe-valves-fittings"),
        &tree::PROCESS,
        &valves_fittings::masters::MASTERS,
    )
    .quick(&[
        "pe-valves-fittings.gate-valve",
        "pe-valves-fittings.globe-valve",
        "pe-valves-fittings.check-valve",
        "pe-valves-fittings.powered-valve",
    ]),
    StencilSpec::closed("pe-annotations", names::in_table(&tables::STENCIL_NAMES, "pe-annotations"), &tree::PROCESS, &annotations::masters::MASTERS)
        .quick(&["pe-annotations.interface-point-1", "pe-annotations.interface-point-2"]),
];

/// A drawing function of a stencil: the figure of a master in the family's drawing words.
type Figure = fn(&str) -> &'static str;

/// The observed facts and the figures of each stencil.
static FIGURES: [(&[Eng], Figure); 16] = [
    (&valve_assembly::facts::FACTS, valve_assembly::draw::figure),
    (&fluid_equipment::facts::FACTS, fluid_equipment::draw::figure),
    (&fluid_valves::facts::FACTS, fluid_valves::draw::figure),
    (&fasteners_1::facts::FACTS, fasteners_1::draw::figure),
    (&fasteners_2::facts::FACTS, fasteners_2::draw::figure),
    (&springs_bearings::facts::FACTS, springs_bearings::draw::figure),
    (&welding::facts::FACTS, welding::draw::figure),
    (&gdt::facts::FACTS, gdt::draw::figure),
    (&equipment_general::facts::FACTS, equipment_general::draw::figure),
    (&heat_exchangers::facts::FACTS, heat_exchangers::draw::figure),
    (&pumps::facts::FACTS, pumps::draw::figure),
    (&vessels::facts::FACTS, vessels::draw::figure),
    (&instruments::facts::FACTS, instruments::draw::figure),
    (&pipelines::facts::FACTS, pipelines::draw::figure),
    (&valves_fittings::facts::FACTS, valves_fittings::draw::figure),
    (&annotations::facts::FACTS, annotations::draw::figure),
];

/// The facts and the figure of master `id`; `None` for a master of another family or a report master.
fn figure_of(id: &str) -> Option<(&'static Eng, Figure)> {
    FIGURES.iter().find_map(|(facts, draw)| facts.iter().find(|e| e.facts.id == id).map(|e| (e, *draw)))
}

/// Every master of the family that is a shape, with its facts, in DiaCraft's order.
#[cfg(test)]
pub(super) fn all() -> impl Iterator<Item = &'static Eng> {
    FIGURES.iter().flat_map(|(facts, _)| facts.iter())
}

/// The figure of master `id` in the family's drawing words.
#[cfg(test)]
pub(super) fn words_of(id: &str) -> &'static str {
    figure_of(id).map_or("", |(_, draw)| draw(id))
}

/// Whether master `id` holds a US size of its own (`Sizes::Variants`): the four masters of the part and assembly pages and the census's copies (the specs' M5).
#[cfg(test)]
pub(super) fn has_us_size(id: &str) -> bool {
    all().any(|e| e.facts.id == id && e.facts.us_in.is_some())
}

/// The two masters whose source gives them no size along one side: Junction dot, a 1-D mark of no length, and General joint, a mark of no width.
#[cfg(test)]
pub(super) fn sizeless(id: &str) -> bool {
    matches!(id, "me-fluid-power-valve-assembly.junction-dot" | "pe-valves-fittings.general-joint")
}

/// Draws the figure of a master the family owns over its descriptor's placeholder.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some((eng, draw)) = figure_of(spec.id) {
        look::finish(eng, draw(spec.id), units, shape);
        behave::after(spec, eng, units, shape);
    } else if spec.report().is_some() {
        behave::report_picture(shape);
    }
}

pub(super) static FAMILY: super::family::Family = super::family::Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    master_names: &tables::MASTER_NAMES,
    series: &[
        ("me-fluid-power-valve-assembly", 980),
        ("me-fluid-power-equipment", 981),
        ("me-fluid-power-valves", 982),
        ("me-fasteners-1", 983),
        ("me-fasteners-2", 984),
        ("me-springs-bearings", 985),
        ("me-welding-symbols", 986),
        ("me-gdt", 987),
        ("pe-equipment-general", 988),
        ("pe-heat-exchangers", 989),
        ("pe-pumps", 990),
        ("pe-vessels", 991),
        ("pe-instruments", 992),
        ("pe-pipelines", 993),
        ("pe-valves-fittings", 994),
        ("pe-annotations", 995),
    ],
    catalog: &tables::CATALOG,
    aliases: &tables::ALIASES,
    keywords: tables::words,
    finish: Some(finish),
    ..super::family::Family::EMPTY
};
