//! **The building services, plant and security stencils** (0.2.6): HVAC Ductwork, HVAC Equipment, Registers Grills and Diffusers, HVAC Controls, HVAC Controls
//! Equipment, Plumbing, the four Pipes and Valves stencils, Shop Floor - Machines and Equipment, Warehouse - Shipping and Receiving, Shop Floor - Storage and Distribution, Alarm and
//! Access Control, Initiation and Annunciation and Video Surveillance: 346 masters in 16 stencils, series 910 to 925 (900 to 906 are the test fixtures' legacy stencils), closed in a new session, under Maps and Floor Plans > Building
//! Plan.
//!
//! The masters follow `/*.md`: what was observed of each (fields M1 to M14) is data in [`tables`], written by the task's generator from the specs, and every drawing
//! is DiaCraft's own ([`looks`]), written from each master's look words (M18). The stencils are drawn to scale: `stencil/scale/table.rs` gives
//! each its scale (MAPSCALE), and a master's size is the spec's, on paper or in drawing units as the table's row reads it.
//!
//! * M7: connection points where the specs observe them, with their kind and direction ([`finish`]); a pipe's or a duct's ends glue to them.
//! * Item 6: ducts' size rows follow their size, show it as a label, and join (`hooks::duct_join`).
//! * The corner letters of the security symbols are drawn from their Shape Data: the mount type at the top right, the technology at the
//!   bottom right and the function at the bottom left, each the letters before " - " of the row's value, so that a change of the row changes the letter at once.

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

/// The finisher of the family: what a master's shape holds besides the generic build ([`finish`]). Any other family's master is left as it is.
fn finish_master(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(extra) = extra_of(spec) {
        finish::finish(spec, extra, units, shape);
    }
}

/// The size rows of the master `spec` that follow its height, when the facts say it is a duct that joins: what `hooks::duct_join`'s own table must hold.
#[cfg(test)]
pub(in crate::stencil) fn joining_ties(spec: &MasterSpec) -> Option<Vec<&'static str>> {
    let duct = extra_of(spec)?.duct.filter(|duct| duct.joins)?;
    Some(duct.ties.iter().filter(|(_, cell)| *cell == "Height").map(|(row, _)| *row).collect())
}

/// Whether `id` is a master of this family.
#[cfg(test)]
pub(super) fn owns(id: &str) -> bool {
    tables::NAMES.iter().any(|(own, _)| *own == id)
}

#[cfg(test)]
mod tests;
