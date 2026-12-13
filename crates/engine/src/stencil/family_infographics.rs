//! **The Infographics stencils** (0.2.6): Pictogram, Statistical Infographic, Step Infographic Shapes and To-Do List, 74 masters in four
//! stencils under More Shapes > Infographics, series 760 to 763, closed in a new session (`/`). The masters are drawn by DiaCraft from
//! the words of the specs (M18) and, for the pictograms, from Tabler Icons outlines: nothing is traced from another application.
//!
//! * [`FAMILY`] is the registration: the stencils, names, series, the catalogue of each master, the import keys, the search words and the finisher.
//! * [`masters`] holds what each spec records of each master (written by the task's generator from the specs); [`kit`] the pieces every drawing shares;
//!   [`pictogram`], [`charts`], [`steps`] and [`todo`] the drawings and the behaviour of each stencil.
//!
//! * Our rule, S-R3 of each spec: every master has the one metric size its spec records (whole US measures, no US file known), and one identity.
//! * Our rule, S-R1 and S-R2: a stencil's Quick Shapes are the masters the reference shows above its divider, in its order.
//! * Our rule: the words of a group stand on its last member, a box over the whole group that paints nothing (`IsTextEditTarget` 0 on
//!   the group); its text size and alignment are M6's. A placeholder sentence of the reference is never copied: DiaCraft shows a short word of its own.
//! * M13: the line weight, line pattern and fill pattern the tester read are the master's own; the colours are the theme's accents and tints.
//! * A handle whose drag the reference showed changing the shape data (a pictogram's share,
//!   a chart's share, Pie Slice) writes the data row (`control_drag_writes`), and the figure follows the data; a handle whose drag changed only the handle and the
//!   members (a donut's hole, an isometric block's height, a task list's width) moves itself and the figure reads it; the rest take the generic rule.

pub(crate) mod charts;
mod kit;
mod masters;
mod pictogram;
mod steps;
pub(crate) mod todo;

use diacraft_doc::Shape;

use super::family::Family;
use super::family_general::figure::{self, Facts, Pen};
use super::{ConnectorLook, LineEnd, MasterSpec, More, Outline, StencilSpec, Units, names, tree};

/// A master that wears nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };

/// The placeholder outline of a figure, its box: the finisher draws over it.
const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// Pie Slice: a one-dimensional shape that draws its own wedge, whose ends glue as a connector's do and which is not routed.
const SLICE: Outline = Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &[] };

/// The series of the first stencil; the family holds 760 to 763 of its band, 760 to 779.
const FIRST_SERIES: u16 = 760;

const fn stencil(id: &'static str, held: &'static [MasterSpec], quick: &'static [&'static str]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&masters::STENCIL_NAMES, id), &tree::INFOGRAPHICS, held).quick(quick)
}

/// The four stencils, in the order of the specs.
static STENCILS: [StencilSpec; 4] = [
    stencil("pictogram", &masters::PICTOGRAM, &masters::PICTOGRAM_QUICK),
    stencil("statistical-infographic", &masters::STATISTICAL, &masters::STATISTICAL_QUICK),
    stencil("step-infographic", &masters::STEPS, &masters::STEPS_QUICK),
    stencil("todo-list", &masters::TODO, &masters::TODO_QUICK),
];

/// Which stencil a master is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Which {
    Pictogram,
    Statistical,
    Steps,
    Todo,
}

/// The facts of a master of this family and its stencil, by its identity; `None` for any other master.
fn facts_of(spec: &MasterSpec) -> Option<(&'static Facts, Which)> {
    let (series, at) = spec.identity;
    let (facts, which): (&'static [Facts], Which) = match series.checked_sub(FIRST_SERIES)? {
        0 => (&masters::PICTOGRAM_FACTS, Which::Pictogram),
        1 => (&masters::STATISTICAL_FACTS, Which::Statistical),
        2 => (&masters::STEPS_FACTS, Which::Steps),
        3 => (&masters::TODO_FACTS, Which::Todo),
        _ => return None,
    };
    let found = facts.get(usize::from(at.checked_sub(1)?)).filter(|f| f.id == spec.id)?;
    Some((found, which))
}

/// The finisher: the figure, members, handles, words, style and rows of a master of this family. Any other family's master is left as it is.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some((facts, which)) = facts_of(spec) else { return };
    let mut pen = Pen::new(facts);
    let mut look = kit::Look::new(facts);
    match which {
        Which::Pictogram => pictogram::draw(facts, &mut pen, &mut look),
        Which::Statistical => charts::draw(facts, &mut pen, &mut look),
        Which::Steps => steps::draw(facts, &mut pen, &mut look),
        Which::Todo => todo::draw(facts, &mut pen, &mut look),
    }
    kit::words_last(&mut pen, &mut look);
    figure::apply(pen, shape);
    figure::frame(facts, units, shape);
    kit::finish(spec, &look, shape);
}

/// The ids of the family's masters, in order.
#[cfg(test)]
pub(super) fn own_ids() -> impl Iterator<Item = &'static str> {
    STENCILS.iter().flat_map(|s| s.masters().iter()).map(|m| m.id)
}

/// The search words of a master of this family (M1, ours), by its id.
fn keywords(id: &str) -> &'static str {
    masters::WORDS.iter().find(|(known, _)| *known == id).map_or("", |(_, words)| words)
}

/// Whether a master of this family drops with a filled body although it is one-dimensional: Pie Slice, a wedge (its M13 records `FillPattern` 1).
pub(super) fn drops_filled(spec: &MasterSpec) -> bool {
    spec.id == charts::PIE_SLICE
}

/// The registration of the family: its stencils follow the earlier ones in More Shapes, in the Infographics category.
pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &masters::STENCIL_NAMES,
    master_names: &masters::NAMES,
    series: &masters::SERIES,
    catalog: &masters::CATALOG,
    aliases: &masters::IMPORT_KEYS,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

#[cfg(test)]
mod tests;
