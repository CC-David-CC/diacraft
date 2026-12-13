//! **The eleven org chart stencils** (0.2.6): Outline (the 0.2.5 Organization Chart Shapes, `orgchart`, series 8, extended to 15 masters and retitled), Shaded, Round, Tab, Stack,
//! Raised, Spacious, Side Bar, Underline, Split (15 masters each, series 384 to 392) and Compact (6 positions, series 393): 156 masters under Business > Organization Chart.
//!
//! The masters follow `-*.md`: what was observed of each (fields M1 to M11) is data in [`tables`], written by the task's generator from the specs, and every
//! drawing is DiaCraft's own, written from each master's look words (M18): a family's look and its design name are the reference's, so
//! each family has a name and a look of its own, and the reference's titles and master names stay import keys and search words.
//!
//! * [`spec`]: the facts the finisher reads ([`spec::Org`]); a family and a kind of master are `hooks::org`'s, which a drop and the menu read without these tables;
//! * [`tables`]: the masters, their catalogue rows, names, aliases, search words and facts; [`data`] and [`actions`]: the Shape Data and the menus every family shares;
//! * [`look`]: each family's drawing; [`build`]: the one builder of all eleven.
//!
//! **A position is a group** (owner ruling, 2026-11-29): the group its family's M4 gives, built to the position group contract (`docs/editing-commands.md`, "The Organization Chart").
//! The titles are groups too; the team frame, Multiple shapes and Three positions are single shapes, and the reporting lines DiaCraft's connector.

mod actions;
mod build;
mod data;
mod look;
mod spec;
mod tables;

pub(in crate::stencil) use tables::OUTLINE;

use diacraft_doc::Text;

use super::family::Family;
use super::{MasterSpec, StencilSpec, Units, names, tree};

/// The registration of the family: the ten new stencils, and the catalogue rows and the finisher of all eleven (the 0.2.5 stencil's line stays in `LEGACY_STENCILS`).
pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    stencil_aliases: &tables::REFERENCE_TITLES,
    master_names: &tables::NAMES,
    series: &tables::SERIES,
    catalog: &tables::CATALOG,
    aliases: &tables::ALIASES,
    keywords: tables::words,
    finish: Some(finish_master),
    ..Family::EMPTY
};

/// A stencil of the family, closed in a new session.
const fn stencil(id: &'static str, held: &'static [MasterSpec]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&tables::STENCIL_NAMES, id), &tree::ORG_CHART, held)
}

/// The first six positions of a stencil, its Quick Shapes (the reference shows the first six masters above its divider).
macro_rules! quick {
    ($stencil:literal) => {
        &[
            concat!($stencil, ".executive"),
            concat!($stencil, ".manager"),
            concat!($stencil, ".position"),
            concat!($stencil, ".assistant"),
            concat!($stencil, ".consultant"),
            concat!($stencil, ".vacancy"),
        ]
    };
}

/// The ten new stencils, closed in a new session, in More Shapes after Outline (the 0.2.5 line of `LEGACY_STENCILS`): **each family in its reference family's place in the reference's
/// list** (owner ruling, 2026-11-29, option (b)): Belt, Bound, Cards, Coin, Notch, Panel, Perspective, Petals, Pip, Shapetacular and Stone are Outline, Shaded, Compact, Round, Tab,
/// Stack, Raised, Spacious, Side Bar, Split and Underline.
static STENCILS: [StencilSpec; 10] = [
    stencil("orgchart-shaded", &tables::SHADED).quick(quick!("orgchart-shaded")),
    // The report did not catch Compact's divider: the catalogue's own Quick Shapes rule.
    stencil("orgchart-compact", &tables::COMPACT),
    stencil("orgchart-round", &tables::ROUND).quick(quick!("orgchart-round")),
    stencil("orgchart-tab", &tables::TAB).quick(quick!("orgchart-tab")),
    stencil("orgchart-stack", &tables::STACK).quick(quick!("orgchart-stack")),
    stencil("orgchart-raised", &tables::RAISED).quick(quick!("orgchart-raised")),
    stencil("orgchart-spacious", &tables::SPACIOUS).quick(quick!("orgchart-spacious")),
    stencil("orgchart-side-bar", &tables::SIDE_BAR).quick(quick!("orgchart-side-bar")),
    stencil("orgchart-split", &tables::SPLIT).quick(quick!("orgchart-split")),
    stencil("orgchart-underline", &tables::UNDERLINE).quick(quick!("orgchart-underline")),
];

/// The finisher's facts of a master of this family, by its identity (the table is in the order of the identities).
fn org_of(spec: &MasterSpec) -> Option<&'static spec::Org> {
    let table = &tables::ORG;
    table.binary_search_by_key(&spec.identity, |o| o.identity).ok().and_then(|at| table.get(at))
}

/// The family and the kind the tables give `spec`: for the test that holds `hooks::org`'s answer from the identity to them.
#[cfg(test)]
pub(in crate::stencil) fn tables_of(spec: &MasterSpec) -> Option<(spec::Look, spec::Kind)> {
    org_of(spec).map(|org| (org.look, org.kind))
}

/// What a position's master holds on its group besides its figure (`orgchart::decorate`): `None` for a master that is no position.
pub(in crate::stencil) fn position_sheet(spec: &MasterSpec, sheet: &mut diacraft_doc::Sheet) -> Option<Text> {
    let org = org_of(spec).filter(|o| o.kind.is_position())?;
    Some(build::position_sheet(spec, org, sheet))
}

/// The finisher of the family: what a master's shape holds besides the generic build. Any other family's master is left as it is.
fn finish_master(spec: &MasterSpec, units: Units, shape: &mut diacraft_doc::Shape) {
    if let Some(org) = org_of(spec) {
        build::finish(spec, org, units, shape);
    }
}

#[cfg(test)]
mod tests;
