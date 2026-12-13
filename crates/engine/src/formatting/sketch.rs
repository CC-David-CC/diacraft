//! The hand-drawn sketch of single shapes: `shape.sketch` writes the six cells of `Additional Effect
//! Properties` (`SketchEnabled`, `SketchAmount`, `SketchLineChange`, `SketchFillChange`, `SketchLineWeight`, `SketchSeed`), and [`sketch_of`] and [`held_of`] read them back.
//! The renderer draws them (`crates/render/src/sketch.rs`).
//!
//! **Turned on**, a shape is given all six as constants: the value the call gives, else the one the shape holds itself (left as it is, with its formula), else DiaCraft's default
//! Without a default written the root style's 0.14, 0.1 and 3 pt would answer. A value that only a master or a style holds is not the shape's own, so the default is
//! written over it. A call that gives a setting and not `on` turns the sketch on (ours, for the shadow).
//!
//! **Turned off**, `SketchEnabled` is written as 0 and nothing else, even where the call gives other values: the shape keeps them for the next time.
//!
//! **`only`** writes exactly the cells whose values the call gives, with no default: how the Format Painter copies the cells its source holds. **It gives no seed
//! either, except with the switch turned on** (`on` true): the shape is then sketched, and keeps the seed it holds of its own, or is given the one made for it where it holds none
//! (the reference application leaves the painted shape its own seed, never the source's). The Format Painter sends no seed; one the call gives is written.
//!
//! **The Format Painter passes the four amounts on as the source takes them**: an amount the source's theme answers is a theme link (`theme`), the
//! call `THEMEVAL()`, and one the source takes from a style ([`SketchFromStyle`]) is written only where the shape painted holds a value of its own there or its master or
//! styles give it another one, so that it goes on following them.
//!
//! **The seed** is made from the ID of the page and the ID of the shape where the shape holds none of its own, or a 0, so the same call on the same drawing writes the same bytes
//! ((a)): no clock and no chance. `new_seed` makes the next one from the seed held.

use diacraft_doc::{CellAddr, Document, SheetRef, Source, splitmix64};

use super::effects::rounded;
use super::look::{Reader, eval_ctx, pattern_shown};
use super::theme_link::{ThemeLink, calls_theme, linked, plan_theme_link};
use super::{Edits, New, targets};
use crate::draw::Problem;

/// The most moved points of a segment (`SketchAmount`, MS-VSDX).
pub const SKETCH_MAX_AMOUNT: f64 = 25.0;
/// The most the line is widened by, in points (`SketchLineWeight`).
pub const SKETCH_MAX_WEIGHT_POINTS: f64 = 50.0;
/// The highest seed.
pub const SKETCH_MAX_SEED: f64 = 65_535.0;

/// What a sketch turned on takes for a value that is neither given nor held: 5 points a segment, 20 percent of the step for the line and for the fill, no extra weight.
const DEFAULT_AMOUNT: f64 = 5.0;
const DEFAULT_CHANGE_PERCENT: f64 = 20.0;
const DEFAULT_WEIGHT_POINTS: f64 = 0.0;

/// Which of the four amounts a call gives come from a style of the shape they were read from: each is written only where the shape holds a value of its own in the cell, or
/// its master or styles give it another one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SketchFromStyle {
    pub amount: bool,
    pub line: bool,
    pub fill: bool,
    pub weight: bool,
}

/// What `shape.sketch` sets. A number outside its range is held to it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchFormat {
    /// `SketchEnabled`. `None` is on, except with `only`, where the cell is not written.
    pub on: Option<bool>,
    /// `SketchAmount`, 0 to 25.
    pub amount: Option<f64>,
    /// `SketchLineChange` as a percent, 0 to 100.
    pub line: Option<f64>,
    /// `SketchFillChange` as a percent, 0 to 100.
    pub fill: Option<f64>,
    /// `SketchLineWeight` in points, 0 to 50.
    pub weight: Option<f64>,
    /// `SketchSeed`, 0 to 65,535.
    pub seed: Option<f64>,
    /// Make a new seed from the one held. Not with `seed`.
    pub new_seed: bool,
    /// Write the cells given and no other.
    pub only: bool,
    /// The amounts that follow the theme: written as the call `THEMEVAL()`, and no setting's constant is written to them.
    pub theme: Option<ThemeLink>,
    /// The amounts that come from a style.
    pub from_style: SketchFromStyle,
}

/// What a sketch a shape shows is made of, as the drawing uses the cells: the amount whole, the changes in percent, the weight in points, the seed whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchLook {
    pub amount: f64,
    pub line: f64,
    pub fill: f64,
    pub weight: f64,
    pub seed: f64,
}

/// The sketch cells a shape holds itself or through its master, each as [`SketchLook`] says a value. A value that only a style or the default gives is `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SketchHeld {
    pub on: Option<bool>,
    pub amount: Option<f64>,
    pub line: Option<f64>,
    pub fill: Option<f64>,
    pub weight: Option<f64>,
    pub seed: Option<f64>,
}

/// The seed of a shape that holds none: from its page's ID and its own. 1 to 65,535, never 0.
fn first_seed(page: u32, shape: u32) -> f64 {
    seed_from((u64::from(page) << 32) | u64::from(shape))
}

fn seed_from(x: u64) -> f64 {
    // The remainder is below 65,535, so the sum is a `u16` and cannot overflow.
    let n = u16::try_from(splitmix64(x) % 65_535).unwrap_or(0).saturating_add(1);
    f64::from(n)
}

fn amount_shown(v: f64) -> f64 {
    v.round().clamp(0.0, SKETCH_MAX_AMOUNT)
}

fn percent_shown(share: f64) -> f64 {
    rounded(share.clamp(0.0, 1.0) * 100.0, 4)
}

fn points_shown(inches: f64) -> f64 {
    rounded((inches * 72.0).clamp(0.0, SKETCH_MAX_WEIGHT_POINTS), 4)
}

fn seed_shown(v: f64) -> f64 {
    v.trunc().rem_euclid(65_536.0)
}

/// Sets the sketch cells of the shapes `ids` of a page, and of the shapes inside them: a group is formatted through its members and its own sheet is not written. → the
/// IDs of the shapes that were changed, in the order the shapes are named.
pub fn format_sketch(doc: &mut Document, page: u32, ids: &[u32], f: &SketchFormat) -> Result<Vec<u32>, Problem> {
    let shapes = targets(doc, page, ids)?;
    let mut edits = Edits::default();
    let mut changed = Vec::new();
    {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        for at in &shapes {
            let Some(id) = doc.shape(at).map(|shape| shape.id) else { continue };
            edits.begin();
            let before = edits.len();
            plan(doc, &reader, &SheetRef::Shape(at.clone()), (page, id), f, &mut edits);
            if edits.len() > before {
                changed.push(id);
            }
        }
    }
    if !edits.is_empty() {
        edits.apply(doc, page)?;
    }
    Ok(changed)
}

/// Whether the shape holds the cell itself: a constant or a formula of its own.
fn holds_own(r: &Reader<'_, '_>, sheet: &SheetRef, name: &str) -> bool {
    r.res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.source == Source::Local)
}

fn plan(doc: &Document, r: &Reader<'_, '_>, sheet: &SheetRef, (page, id): (u32, u32), f: &SketchFormat, edits: &mut Edits) {
    let direct = CellAddr::direct;
    let off = f.on == Some(false);
    if !f.only {
        edits.put(doc, sheet, direct("SketchEnabled"), &New::whole(u32::from(!off)));
        if off {
            return;
        }
    } else if let Some(on) = f.on {
        edits.put(doc, sheet, direct("SketchEnabled"), &New::whole(u32::from(on)));
    }
    // Each of the four: the value given, in the cell's unit; else, unless `only`, the default where the shape holds no value of its own. An amount the theme link names is the
    // theme's call, written after, and one that comes from a style is left where the shape reads the same from its own master or styles.
    let amount = (f.amount.map(amount_shown), DEFAULT_AMOUNT, f.from_style.amount);
    let line = (f.line.map(|v| v.clamp(0.0, 100.0)), DEFAULT_CHANGE_PERCENT, f.from_style.line);
    let fill = (f.fill.map(|v| v.clamp(0.0, 100.0)), DEFAULT_CHANGE_PERCENT, f.from_style.fill);
    let weight = (f.weight.map(|v| v.clamp(0.0, SKETCH_MAX_WEIGHT_POINTS)), DEFAULT_WEIGHT_POINTS, f.from_style.weight);
    for (name, (given, default, from_style), per_unit) in
        [("SketchAmount", amount, 1.0), ("SketchLineChange", line, 100.0), ("SketchFillChange", fill, 100.0), ("SketchLineWeight", weight, 72.0)]
    {
        if linked(f.theme.as_ref(), name) {
            continue;
        }
        let value = given.or_else(|| (!f.only && !holds_own(r, sheet, name)).then_some(default));
        if let Some(v) = value
            && !(from_style && inherits_the_same(r, sheet, name, v))
        {
            edits.put(doc, sheet, direct(name), &New::number(rounded(v / per_unit, 9)));
        }
    }
    let held = holds_own(r, sheet, "SketchSeed").then(|| seed_shown(r.num(sheet, &direct("SketchSeed"), 0.0))).filter(|seed| *seed != 0.0);
    let seed = if let Some(seed) = f.seed {
        Some(seed.clamp(0.0, SKETCH_MAX_SEED).round())
    } else if f.new_seed {
        // `held` is a whole number from 1 to 65,535 here.
        Some(held.map_or_else(|| first_seed(page, id), |old| seed_from(old as u64)))
    } else {
        // The shape keeps the seed it holds. One that holds none is given its first, unless `only` leaves the switch alone.
        (held.is_none() && (!f.only || f.on == Some(true))).then(|| first_seed(page, id))
    };
    if let Some(seed) = seed {
        edits.put(doc, sheet, direct("SketchSeed"), &New::number(seed));
    }
    if let Some(link) = &f.theme {
        plan_theme_link(doc, r, sheet, link, edits);
    }
}

/// Whether the shape holds no value of its own in the amount `name` and its master or styles give it `shown` there, in the units of [`SketchLook`], as a constant: a theme's
/// call is another formula.
fn inherits_the_same(r: &Reader<'_, '_>, sheet: &SheetRef, name: &str, shown: f64) -> bool {
    if holds_own(r, sheet, name) || calls_theme(r, sheet, name) {
        return false;
    }
    let num = |default: f64| r.num(sheet, &CellAddr::direct(name), default);
    let there = match name {
        "SketchAmount" => amount_shown(num(DEFAULT_AMOUNT)),
        "SketchLineWeight" => points_shown(num(0.0)),
        _ => percent_shown(num(0.0)),
    };
    (there - shown).abs() < 1.0e-6
}

/// The sketch the shape at `sheet` shows: `None` while `SketchEnabled` is false, and for a shape that paints no fill and no line, which has nothing to sketch.
pub(super) fn sketch_of(r: &Reader<'_, '_>, sheet: &SheetRef) -> Option<SketchLook> {
    let direct = CellAddr::direct;
    let num = |name: &str, default: f64| r.num(sheet, &direct(name), default);
    let painted = |name: &str| pattern_shown(num(name, 0.0)).round() != 0.0;
    if num("SketchEnabled", 0.0) == 0.0 || !(painted("FillPattern") || painted("LinePattern")) {
        return None;
    }
    Some(SketchLook {
        amount: amount_shown(num("SketchAmount", DEFAULT_AMOUNT)),
        line: percent_shown(num("SketchLineChange", 0.0)),
        fill: percent_shown(num("SketchFillChange", 0.0)),
        weight: points_shown(num("SketchLineWeight", 0.0)),
        seed: seed_shown(num("SketchSeed", 0.0)),
    })
}

/// The sketch cells the shape at `sheet` holds itself or through its master, as a shape operation tells what a shape holds (`draw/shapeops/look.rs`): a formula found there, or a
/// value found there with no formula of a style behind it (`F="Inh"` from a style goes on following the style).
pub(super) fn held_of(r: &Reader<'_, '_>, sheet: &SheetRef) -> SketchHeld {
    let held = |name: &str, default: f64| -> Option<f64> {
        let addr = CellAddr::direct(name);
        let found = r.res.resolve(sheet, &addr)?;
        let here = |source: &Source| matches!(source, Source::Local | Source::Master(_));
        let ours = here(&found.formula.source) || (here(&found.value.source) && !matches!(found.formula.source, Source::Style { .. }));
        ours.then(|| r.num(sheet, &addr, default))
    };
    SketchHeld {
        on: held("SketchEnabled", 0.0).map(|v| v != 0.0),
        amount: held("SketchAmount", DEFAULT_AMOUNT).map(amount_shown),
        line: held("SketchLineChange", 0.0).map(percent_shown),
        fill: held("SketchFillChange", 0.0).map(percent_shown),
        weight: held("SketchLineWeight", 0.0).map(points_shown),
        seed: held("SketchSeed", 0.0).map(seed_shown),
    }
}

/// The first seed a sketch command writes. Run with `cargo xtask kani` (`docs/development.md`, Proofs).
#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// `seed_from` (`1 + (splitmix64(key) mod 65535)`) for **every** key: a whole number from 1 to 65,535, never 0, so a seed written is never the 0 that asks for
    /// a first seed again. (Covers name keys: one that asks for a given seed asks the solver to undo the mix.)
    #[kani::proof]
    fn a_first_sketch_seed_is_a_whole_number_from_1_to_65535() {
        let key: u64 = kani::any();
        let seed = seed_from(key);
        assert!((1.0..=65_535.0).contains(&seed));
        assert!(seed == seed.trunc());
        kani::cover!(key == u64::MAX, "the largest key");
        kani::cover!(key == 0, "the key 0");
    }
}
