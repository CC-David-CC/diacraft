//! The sample drawing a tile of the Effects and Connectors menus shows (the design of the theme schemes).
//! A window renders it with the renderer of the canvas, so a tile shows what a press on it gives, save that an
//! Effects sample limits its soft edges to [`TILE_SOFT_EDGES_SHARE`] of the rectangle's shorter side.
//!
//! The sample is a drawing of its own: one page of 1.0 by 0.75 inches that selects what the page on view selects, but with the scheme's number in the
//! one cell of its kind. It holds the part `theme.effects` or `theme.connectors` would give the page, made in memory and never added to the
//! drawing, and, where the page's colours or typefaces are another part's, that part (a colour set's colours are in the first). A page whose colours
//! are a custom set keeps them in the sample too: its sample has the set's master, the set's part and the formula that names the master. An Effects
//! sample is one rectangle; a Connectors sample is two squares and the connector between them. Each follows the `Theme` style as a shape put on a
//! themed page does.
//!
//! **Bounded**: at most three shapes, three parts and one master, nothing of the drawing is copied but those, and the recalculation is held to
//! [`PREVIEW_STEPS`].

use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Since, Value as Calc};
use diacraft_doc::{Cell, CellAddr, Document, Master, Owner, SchemeId, SheetRef, Theme, Value};

use super::apply::{Selection, add_theme_part, follow_page_theme, recalculate, selection_of, write_page_cells};
use super::composite::{ListKind, composite_part};
use super::custom::{CustomSet, colour_formula, set_of_page, stands_for};
use super::preview::PREVIEW_STEPS;
use super::schemes::OfferedScheme;
use super::style::{Base, ensure_theme_style};
use crate::draw::pen::edit::add_drawn_shape_above;
use crate::draw::pen::{self, Settings, Tool};
use crate::draw::{End, Problem, SizeChoice, add_connector, set_size, shape_mut};

/// The one page of a sample.
const PAGE: u32 = 1;
/// The size of the page, in inches.
const SIZE: (f64, f64) = (1.0, 0.75);
/// Two opposite corners of the rectangle of an Effects sample: 0.6 by 0.4 inches at the centre.
const RECTANGLE: [(f64, f64); 2] = [(0.2, 0.175), (0.8, 0.575)];
/// The most of a sample's shorter side that a tile lets its soft edges take: **one eighth** (0.05 inch, 3.6 points, of the Effects rectangle).
/// **A project rule for tiles** (owner ruling (a)) until the census reads the reference's tile. It limits the sample alone: a press on
/// the tile still gives the scheme's full size.
const TILE_SOFT_EDGES_SHARE: f64 = 1.0 / 8.0;
/// The cell of a shape's soft edges size, a length (`SoftEdgesSize`).
const SOFT_EDGES: &str = "SoftEdgesSize";
/// Two opposite corners of each square of a Connectors sample: 0.18 inches, at the lower left and the upper right.
const SQUARES: [[(f64, f64); 2]; 2] = [[(0.06, 0.06), (0.24, 0.24)], [(0.76, 0.51), (0.94, 0.69)]];
/// The connection points of a drawn rectangle the connector is glued to, the middles of its right and left sides: from the right of the first square
/// to the left of the second, a right-angle route has two bends.
const RIGHT: u32 = 3;
const LEFT: u32 = 1;

/// The sample drawing for the tile of `scheme` in the menu of `kind`, in the theme of page `page` of `doc`. The drawing `doc` is not changed. A page
/// with no theme has no sample.
pub fn scheme_sample(doc: &Document, page: u32, kind: ListKind, scheme: &OfferedScheme) -> Result<Document, Problem> {
    let now = selection_of(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if !now.is_themed() {
        return Err(Problem::failed(format!("page {page} has no theme: apply one first")));
    }
    let target = match kind {
        ListKind::Effects => Selection { effects: scheme.number, ..now },
        ListKind::Connectors => Selection { connectors: scheme.number, ..now },
    };
    let mut sample = Document::new_blank();
    set_size(&mut sample, PAGE, SizeChoice::Custom { width: SIZE.0, height: SIZE.1 })?;
    let set = set_of_page(doc, page);
    add_parts(&mut sample, doc, now, target, kind, scheme, set.as_ref())?;
    let formula = set.as_ref().map(|set| add_set_master(&mut sample, doc, set)).transpose()?;
    write_page_cells(&mut sample, PAGE, target.numbers(), formula.as_deref())?;
    ensure_theme_style(&mut sample, Base::Root)?;
    let effects = match kind {
        ListKind::Effects => Some(rectangle(&mut sample, RECTANGLE)?),
        ListKind::Connectors => {
            let [low, high] = SQUARES;
            let from = End::Shape { id: rectangle(&mut sample, low)?, point: Some(RIGHT) };
            let to = End::Shape { id: rectangle(&mut sample, high)?, point: Some(LEFT) };
            let connector = add_connector(&mut sample, PAGE, &from, &to)?;
            follow_page_theme(&mut sample, PAGE, connector.id)?;
            None
        }
    };
    let before = Since::of(&sample);
    recalculate(&mut sample, &before, PAGE, &Budget::with_steps(PREVIEW_STEPS))?;
    if let Some(id) = effects {
        let [low, high] = RECTANGLE;
        let shorter_side = (high.0 - low.0).min(high.1 - low.1);
        limit_soft_edges(&mut sample, id, shorter_side)?;
    }
    Ok(sample)
}

/// Limits the soft edges the rectangle `id` of the sample shows, after the scheme's effects are on it, to [`TILE_SOFT_EDGES_SHARE`] of
/// `shorter_side`; a rectangle whose soft edges are already that small is left as it is. The size is written as the rectangle's own cell, so
/// **only the tile changes**: the drawing and a press on the tile keep the scheme's size.
fn limit_soft_edges(sample: &mut Document, id: u32, shorter_side: f64) -> Result<(), Problem> {
    let limit = shorter_side * TILE_SOFT_EDGES_SHARE;
    let at = sample.find_shape(Owner::Page(PAGE), id).ok_or_else(|| Problem::failed("the sample's rectangle is not there"))?;
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    let now = match diacraft_calc::evaluate(sample, &CellAddress::new(SheetRef::Shape(at.clone()), CellAddr::direct(SOFT_EDGES)), &mut ctx) {
        Calc::Number(q) if q.stored.is_finite() => q.stored,
        _ => return Ok(()),
    };
    if now <= limit {
        return Ok(());
    }
    let Some(value) = Value::from_number(limit) else { return Ok(()) };
    let shape = shape_mut(sample, PAGE, &at.path).ok_or_else(|| Problem::failed("the sample's rectangle is not there"))?;
    Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct(SOFT_EDGES), Cell::constant(value)).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// A rectangle as the Rectangle tool draws it between two corners, following the page's theme. Returns its `ID`.
fn rectangle(sample: &mut Document, corners: [(f64, f64); 2]) -> Result<u32, Problem> {
    let drawn = pen::draw(Tool::Rectangle, &corners, &Settings::default())?;
    let made = add_drawn_shape_above(sample, PAGE, Tool::Rectangle, &drawn, 0)?;
    follow_page_theme(sample, PAGE, made.id)?;
    Ok(made.id)
}

/// One of the scheme ids a part carries.
type SchemeOf = fn(&Theme) -> Option<&SchemeId>;

fn colour_scheme(theme: &Theme) -> Option<&SchemeId> {
    theme.color_scheme_id.as_ref()
}

fn font_scheme(theme: &Theme) -> Option<&SchemeId> {
    theme.font_scheme_id.as_ref()
}

/// Gives the sample the master of the page's custom colour set, where its colours are read from, and returns the formula by which the sample's
/// colour cell names it.
fn add_set_master(sample: &mut Document, doc: &Document, set: &CustomSet) -> Result<String, Problem> {
    let master = doc.masters.iter().find(|m| m.id == set.master).ok_or_else(|| Problem::failed("the custom set has no master"))?;
    sample.add_master(Master::clone(master))?;
    colour_formula(sample, set)
}

/// Gives the sample the parts its page reads: the one that carries the lists and the colour set of `target`, the part of the page's custom colour
/// set, and the parts of the page's colours and typefaces where those carry other numbers, each the first of the drawing that carries the number,
/// as `calc` picks it. A custom set's part is found by its master's `UniqueID`, since every custom part carries the number 65535.
fn add_parts(
    sample: &mut Document,
    doc: &Document,
    now: Selection,
    target: Selection,
    kind: ListKind,
    scheme: &OfferedScheme,
    set: Option<&CustomSet>,
) -> Result<(), Problem> {
    let (lists, _) = composite_part(doc, now, target, Some((kind, scheme)))?;
    add_theme_part(sample, &lists)?;
    if let Some(part) = set.and_then(|set| doc.themes.iter().find(|t| stands_for(t, &set.guid))) {
        add_theme_part(sample, &part.bytes)?;
    }
    let wanted: [(SchemeOf, u32); 2] = [(colour_scheme, target.colours), (font_scheme, target.fonts)];
    for (id, number) in wanted {
        let carries = |t: &Theme| id(t).is_some_and(|i| i.scheme_enum == number);
        if sample.themes.iter().any(|t| carries(t)) {
            continue;
        }
        if let Some(part) = doc.themes.iter().find(|t| carries(t)) {
            add_theme_part(sample, &part.bytes)?;
        }
    }
    Ok(())
}
