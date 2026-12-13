//! **The Building Plan stencils** (0.2.6): Resources, Walls, Doors and Windows, Walls, Shell and Structure, Building Core, Electrical and Telecom, Office Furniture,
//! Office Accessories, Office Equipment, Cubicles, Furniture, Appliances, Bath and Kitchen Plan, Cabinets and the three crime-scene stencils (Evidence, Indoor, Outdoor): 453 masters in 16
//! stencils, series 640 to 655, and the nine older files as stencils of their own titled "(Classic)" (211 masters, series 656 to 664), closed in a new session, under Maps and Floor
//! Plans > Building Plan.
//!
//! The masters follow `/*.md`: what was observed of each (fields M1 to M14) is data in [`tables`], written by the task's generator from the specs, and every drawing
//! is DiaCraft's own ([`looks`]), written from each master's look words (M18). The stencils are drawn to scale: `stencil/scale/table.rs` gives
//! each its scale (MAPSCALE), and a master's size is the spec's, on paper or in drawing units as the table's row reads it.
//!
//! * The owner's ruling of 2026-11-29: an older file is a stencil of its own, `<id>-classic`, titled "<title> (Classic)" and found by "<title> - 2013".
//!   Each of its masters is a definition of its own (its own series and identity): a namesake is the current master's facts with the older file's recorded differences (size, menu),
//!   an older master of its own is built from its light form, drawn as the current master it is closest to.
//! * Door schedule, Window schedule, Space report, Asset report and Move report are report masters: their drop runs the report (`crate::report`) and places
//!   no shape; the Shapes window's tile draws a small table.
//! * Track light, Troffer fluores, Surface fluores and Surface ceiling light, masters of the US file only that the scale table measures, are hidden masters of
//!   Electrical and Telecom: a drop by id gives them, at their US drawing size.

mod evidence;
mod finish;
mod looks;
mod spec;
mod tables;

use diacraft_doc::Shape;

use super::family::Family;
use super::{MasterSpec, Units};

/// The registration of the family.
pub(super) static FAMILY: Family = Family {
    stencils: &tables::STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    stencil_aliases: &tables::STENCIL_TITLES,
    master_names: &tables::NAMES,
    series: &tables::SERIES,
    catalog: &tables::CATALOG,
    aliases: &tables::ALIASES,
    keywords: tables::words,
    finish: Some(finish_master),
    ..Family::EMPTY
};

/// The finisher's facts of a master of this family, by its identity (the table is in the order of the identities).
fn extra_of(spec: &MasterSpec) -> Option<&'static spec::Extra> {
    let table = &tables::EXTRAS;
    table.binary_search_by_key(&spec.identity, |e| e.identity).ok().and_then(|at| table.get(at))
}

/// Whether the family's tables make `spec` a marker that measures from a reference point: for the test that holds the hooks' table to them.
#[cfg(test)]
pub(in crate::stencil) fn measures(spec: &MasterSpec) -> bool {
    extra_of(spec).is_some_and(|extra| extra.measure)
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`finish`]). Any other family's master is left as it is.
fn finish_master(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(extra) = extra_of(spec) {
        finish::finish(spec, extra, units, shape);
    }
}

/// Whether `id` is a master of this family.
#[cfg(test)]
pub(super) fn owns(id: &str) -> bool {
    tables::NAMES.iter().any(|(own, _)| *own == id)
}

#[cfg(test)]
mod tests;
