//! **The site, landscape and map stencils** (0.2.6): under Maps and Floor Plans > Building Plan, Parking and Roads, Vehicles, Site Accessories, Planting, Garden
//! Accessories, Sport Fields and Recreation, Irrigation and Points of Interest; under Maps and Floor Plans > Map, Road Shapes, Metro Shapes, Landmark Shapes, Recreation Shapes,
//! Transportation Shapes and Directional Map Shapes 3D: 402 masters and 12 fill patterns in 14 stencils, series 840 to 853, and the seven older files as stencils of their own titled
//! "(Classic)" (192 masters, series 854 to 860), closed in a new session.
//!
//! The masters follow `/*.md`: what was observed of each (fields M1 to M14) is data in [`tables`], written by the task's generator from the specs, and every drawing
//! is DiaCraft's own ([`looks`]), written from each master's look words (M18). The building plan stencils are drawn to scale and the map
//! pieces are not: `stencil/scale/table.rs` gives each its scale (MAPSCALE), and a master's size is the spec's, on paper or in drawing units as the table's row reads it.
//!
//! * The owner's ruling of 2026-11-29: an older file is a stencil of its own, `<id>-classic`, titled "<title> (Classic)" and found by "<title> - 2013". Each
//!   of its masters is a definition of its own: a namesake is the current master's facts with the older file's recorded differences (size, menu), an older master of its own is built
//!   from its light form, drawn as the current master it is closest to.
//! * The European Union plate of Transportation Shapes is left out: no master, no drop, no search hit, no alias. A drawing that holds the reference's
//!   copy keeps its own copy, as every drawing does with a master the catalogue does not know. Its ordinal is never used.
//! * The twelve tiles of Garden Accessories are fill patterns only: hidden masters that declare a repeated fill pattern (`Catalog::pattern`), offered in the
//!   fill pattern list while Garden Accessories is open, and never dropped as scenery (a drop by id is refused in words, `shape.drop`).
//! * The stencils' own rules: road widths from the page (`hooks::road_width`), smart roads and junctions (`hooks::smart_roads`), parking that lays itself
//!   out (`hooks::parking`), and the show and hide items of the menus ([`finish`]).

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

/// The behaviour codes of the width handle of a road or a metro line, as the family's tables have it: for the test that holds the hooks' table to them.
#[cfg(test)]
pub(in crate::stencil) fn width_handle(spec: &MasterSpec) -> Option<(u8, u8)> {
    let handle = extra_of(spec)?.handles.first()?;
    matches!(handle.tip, "Modify Road Width" | "Modify Metro Line Width").then_some((handle.xcon, handle.ycon))
}

/// The Shape Data rows a drop of `spec` puts on the page when it has none of that name: a road's and a metro line's base width; none for any other master.
pub(super) fn page_data(spec: &MasterSpec) -> &'static [super::FieldDef] {
    extra_of(spec).map_or(&[], |extra| extra.page)
}

/// Whether a drop of the one-dimensional master `spec` holds a solid fill (the rule): a body its spec records filled, which its look draws (a smart road's band, a transfer
/// station's rings, a junction number's square).
pub(super) fn drops_filled(spec: &MasterSpec) -> bool {
    extra_of(spec).is_some_and(|extra| extra.writes.iter().any(|w| w.section.is_empty() && w.cell == "FillPattern" && w.formula == "1"))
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
