//! The family of the core Flowchart stencils (`family.rs`; series 256 to 279 for its new ones): Miscellaneous Flowchart Shapes, IDEF0 Diagram Shapes, SDL Diagram Shapes, Pin
//! Marking Shapes and Process Steps as new stencils, and what is known of the masters of Basic Flowchart and Arrow Shapes. Every value comes from the clean per-master specifications under
//! `/` (`basic.rs`, `tables.rs`); every drawing is DiaCraft's own, written from each master's own look words (M18).

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Shape, Value};

use super::family::{Alias, Family};
use super::meta::{Catalog, Units};
use super::{MasterSpec, StencilSpec, flowchart, number_text, put};
#[cfg(feature = "stencil-tables")]
use super::{bpmn, names, tree, xfunc};

#[cfg(feature = "stencil-tables")]
mod arrow_figures;
pub(super) mod basic;
pub(super) mod controls;
#[cfg(feature = "stencil-tables")]
pub(super) mod draw;
#[cfg(feature = "stencil-tables")]
mod groups;
#[cfg(feature = "stencil-tables")]
mod idef0_figures;
#[cfg(feature = "stencil-tables")]
pub(super) mod looks;
#[cfg(feature = "stencil-tables")]
mod misc_figures;
#[cfg(feature = "stencil-tables")]
mod pin_figures;
#[cfg(feature = "stencil-tables")]
mod sdl_figures;
#[cfg(feature = "stencil-tables")]
mod step_figures;
#[cfg(feature = "stencil-tables")]
pub(super) mod tables;
#[cfg(test)]
mod tests;

use controls::{Handle, Outline};

/// What the finisher puts on a master besides its dress and its catalogue rows.
#[derive(Clone, Copy)]
pub(super) struct Extra {
    pub identity: (u16, u16),
    /// Text margins, in points (M6).
    pub margin_pt: f64,
    /// Left, right, top and bottom margins, in points, where they are not all [`Extra::margin_pt`] (M6).
    pub margins: Option<[f64; 4]>,
    /// `HorzAlign` (0 left, 1 centre, 2 right) and `VerticalAlign` (0 top, 1 middle, 2 bottom); a value of 1 is the dress's own and writes no cell.
    pub align: (u8, u8),
    /// Control handles (M8).
    pub handles: &'static [Handle],
    /// Geometry written as formulas, in place of the table's.
    pub outlines: &'static [Outline],
    /// Menu rows shown in a flyout, and rows that start a group (M11).
    pub flyout: &'static [&'static str],
    pub begins: &'static [&'static str],
    /// Shape Data rows the shape keeps hidden (M10).
    pub hidden_data: &'static [&'static str],
    /// The span of a one-dimensional master's ends where they are no plain line of its width to the right: across and up, in inches (M5).
    pub span: Option<(f64, f64)>,
    /// Menu rows whose tick follows a formula (a toggle's cell, or the rows a handler sets): the row and the `Checked` formula (M11).
    pub checks: &'static [(&'static str, &'static str)],
    /// Menu rows whose place in a flyout, or whose start of a group, follows a formula, in place of [`Extra::flyout`] or [`Extra::begins`]: the row and the `FlyoutChild` or `BeginGroup`
    /// formula (an activity's Call item, which stands in Boundary's flyout while the activity is a collapsed sub-process).
    pub flyout_when: &'static [(&'static str, &'static str)],
    pub begins_when: &'static [(&'static str, &'static str)],
}

impl Extra {
    pub(super) const NONE: Extra = Extra {
        identity: (0, 0),
        margin_pt: 2.0,
        margins: None,
        align: (1, 1),
        handles: &[],
        outlines: &[],
        flyout: &[],
        begins: &[],
        hidden_data: &[],
        span: None,
        checks: &[],
        flyout_when: &[],
        begins_when: &[],
    };
}

/// The Cross-Functional Flowchart masters' text margins (4 pt on every side), by identity.
#[cfg(feature = "stencil-tables")]
static XFUNC_EXTRAS: [Extra; 7] = {
    const fn at(ordinal: u16) -> Extra {
        Extra { identity: (7, ordinal), margin_pt: 4.0, ..Extra::NONE }
    }
    [at(1), at(2), at(3), at(4), at(5), at(6), at(7)]
};

/// The extras of a master, by its identity: each table is in the order of its identities, so a master costs a binary search of each.
fn extra_of(spec: &MasterSpec) -> Option<&'static Extra> {
    extra_tables().into_iter().find_map(|table| table.binary_search_by_key(&spec.identity, |e| e.identity).ok().and_then(|at| table.get(at)))
}

#[cfg(feature = "stencil-tables")]
fn extra_tables() -> [&'static [Extra]; 4] {
    [&basic::EXTRAS[..], &XFUNC_EXTRAS[..], &bpmn::tables::EXTRAS[..], &tables::GENERATED_EXTRAS[..]]
}

/// The extras of Basic Flowchart, which every program has.
#[cfg(not(feature = "stencil-tables"))]
fn extra_tables() -> [&'static [Extra]; 1] {
    [&basic::EXTRAS[..]]
}

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A length of `pt` points, as a cell that shows points.
fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

/// The finisher of every master of this family (ours): the text margins and alignment, the control handles and the geometry that reads them, the menu's flyout and groups,
/// and the Shape Data rows the shape keeps hidden.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some(extra) = extra_of(spec) else { return };
    let size = spec.size_in(units);
    text_cells(extra, shape);
    if !extra.handles.is_empty() {
        let section = controls::controls_section(extra.handles, size);
        Arc::make_mut(&mut shape.sheet).insert_section(usize::MAX, Arc::new(section));
    }
    if !extra.outlines.is_empty() {
        controls::replace_geometry(shape, extra.outlines, extra.handles, size);
    }
    menu_cells(extra, shape);
    hide_data(extra, shape);
    own_ends(extra, shape);
}

/// The ends of a one-dimensional master whose drop is no plain line to the right, which the drop reads.
fn own_ends(extra: &Extra, shape: &mut Shape) {
    let Some((across, up)) = extra.span else { return };
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, inches) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", across), ("EndY", up)] {
        put(&mut sheet.cells, name, Cell::constant(Value::from_text(&number_text(inches))).with_unit("IN"));
    }
}

/// Margins and alignment (M6).
fn text_cells(extra: &Extra, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let margins = extra.margins.unwrap_or([extra.margin_pt; 4]);
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(margins) {
        put(&mut sheet.cells, name, points(pt));
    }
    if extra.align.1 != 1 {
        put(&mut sheet.cells, "VerticalAlign", constant(&extra.align.1.to_string()));
    }
    if extra.align.0 != 1 {
        let mut section = Section::new("Paragraph", None);
        let mut row = Row { ix: Some(0), ..Row::default() };
        put(&mut row.cells, "HorzAlign", constant(&extra.align.0.to_string()));
        section.append_row(Arc::new(row));
        sheet.insert_section(usize::MAX, Arc::new(section));
    }
}

/// Sets `cell` on the rows of `section` whose name is one of `names`.
fn mark_rows(shape: &mut Shape, section: &str, names: &[&str], cell: &str, value: &Cell) {
    if names.is_empty() {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for held in sheet.sections.iter_mut().filter(|s| s.name.as_str() == section) {
        let held = Arc::make_mut(held);
        for row in held.rows.iter_mut() {
            if row.name.as_deref().is_some_and(|n| names.contains(&n)) {
                put(&mut Arc::make_mut(row).cells, cell, value.clone());
            }
        }
    }
}

fn menu_cells(extra: &Extra, shape: &mut Shape) {
    mark_rows(shape, "Actions", extra.flyout, "FlyoutChild", &constant("1").with_unit("BOOL"));
    mark_rows(shape, "Actions", extra.begins, "BeginGroup", &constant("1").with_unit("BOOL"));
    for (cell, formulas) in [("Checked", extra.checks), ("FlyoutChild", extra.flyout_when), ("BeginGroup", extra.begins_when)] {
        for (row, formula) in formulas {
            mark_rows(shape, "Actions", &[row], cell, &Cell::with_formula(formula, None).with_unit("BOOL"));
        }
    }
}

fn hide_data(extra: &Extra, shape: &mut Shape) {
    mark_rows(shape, "Property", extra.hidden_data, "Invisible", &constant("1").with_unit("BOOL"));
}

/// `a` followed by `b`, as one table made when the program is built (`N` is `A + B`).
const fn joined<T: Copy, const A: usize, const B: usize, const N: usize>(a: [T; A], b: [T; B]) -> [T; N] {
    const {
        assert!(N == A + B && A > 0);
    };
    let mut out = [a[0]; N];
    let mut at = 0;
    while at < A {
        out[at] = a[at];
        at += 1;
    }
    let mut next = 0;
    while next < B {
        out[A + next] = b[next];
        next += 1;
    }
    out
}

#[cfg(feature = "stencil-tables")]
const CORE_NAMES_HELD: usize = basic::NAMES.len() + xfunc::NAMES.len();
#[cfg(feature = "stencil-tables")]
const CORE_NAMES: [(&str, &str); CORE_NAMES_HELD] = joined(basic::NAMES, xfunc::NAMES);
#[cfg(feature = "stencil-tables")]
const NAMES_HELD: usize = CORE_NAMES_HELD + tables::NAMES.len();
#[cfg(feature = "stencil-tables")]
static MASTER_NAMES: [(&str, &str); NAMES_HELD] = joined(CORE_NAMES, tables::NAMES);
#[cfg(feature = "stencil-tables")]
const CORE_CATALOG_HELD: usize = flowchart::CATALOGS.len() + xfunc::CATALOGS.len();
#[cfg(feature = "stencil-tables")]
static CORE_CATALOG: [((u16, u16), &Catalog); CORE_CATALOG_HELD] = joined(flowchart::CATALOGS, xfunc::CATALOGS);
#[cfg(feature = "stencil-tables")]
const OLDER_CATALOG_HELD: usize = CORE_CATALOG_HELD + bpmn::tables::CATALOGS.len();
#[cfg(feature = "stencil-tables")]
static OLDER_CATALOG: [((u16, u16), &Catalog); OLDER_CATALOG_HELD] = joined(CORE_CATALOG, bpmn::tables::CATALOGS);
#[cfg(feature = "stencil-tables")]
const CATALOG_HELD: usize = OLDER_CATALOG_HELD + tables::GENERATED_CATALOG.len();
#[cfg(feature = "stencil-tables")]
static CATALOG: [((u16, u16), &Catalog); CATALOG_HELD] = joined(OLDER_CATALOG, tables::GENERATED_CATALOG);
#[cfg(feature = "stencil-tables")]
const ALIASES_HELD: usize = basic::ALIASES.len() + tables::GENERATED_ALIASES.len();
#[cfg(feature = "stencil-tables")]
static ALIASES: [Alias; ALIASES_HELD] = joined(basic::ALIASES, tables::GENERATED_ALIASES);

#[cfg(feature = "stencil-tables")]
/// The search words of a master of this family, by id.
fn keywords(id: &str) -> &'static str {
    match basic::keywords(id) {
        "" => tables::generated_keywords(id),
        words => words,
    }
}

/// The stencils this family adds, closed in a new session, in the Flowchart folder.
#[cfg(feature = "stencil-tables")]
static STENCILS: [StencilSpec; 5] = [
    StencilSpec::closed("flowchart-misc", names::in_table(&tables::STENCIL_NAMES, "flowchart-misc"), &tree::FLOWCHART, &tables::FLOWCHART_MISC)
        .quick(&tables::QUICK_FLOWCHART_MISC),
    StencilSpec::closed("idef0", names::in_table(&tables::STENCIL_NAMES, "idef0"), &tree::FLOWCHART, &tables::IDEF0).quick(&tables::QUICK_IDEF0),
    StencilSpec::closed("sdl", names::in_table(&tables::STENCIL_NAMES, "sdl"), &tree::FLOWCHART, &tables::SDL).quick(&tables::QUICK_SDL),
    StencilSpec::closed("pin-marking", names::in_table(&tables::STENCIL_NAMES, "pin-marking"), &tree::FLOWCHART, &tables::PIN_MARKING)
        .quick(&tables::QUICK_PIN_MARKING),
    StencilSpec::closed("process-steps", names::in_table(&tables::STENCIL_NAMES, "process-steps"), &tree::FLOWCHART, &tables::PROCESS_STEPS)
        .quick(&tables::QUICK_PROCESS_STEPS),
];

/// What every program has of the core Flowchart family: what the catalogue knows of the masters of Basic Flowchart Shapes, and their finishing. Names, aliases and search words are
/// the stencil index's.
#[cfg(not(feature = "stencil-tables"))]
pub(super) static FAMILY: Family = Family { catalog: &flowchart::CATALOGS, finish: Some(finish), ..Family::EMPTY };

/// The core Flowchart family.
#[cfg(feature = "stencil-tables")]
pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    master_names: &MASTER_NAMES,
    series: &tables::SERIES,
    catalog: &CATALOG,
    aliases: &ALIASES,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};
