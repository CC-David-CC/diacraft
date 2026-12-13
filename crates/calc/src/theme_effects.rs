//! The effect cells a theme answers (the table; `shape-effects.md`):
//! the glow, the reflection, the soft edges, the top bevel with its contour, material and light, and the five sketch cells.
//!
//! **Where each is read.** The entry the effect matrix picks of the effect or connector scheme's `a:effectStyleLst`. For a sketch it is the
//! `vt:lineStyle` of the same number, which runs one position ahead: the **effect** matrix picks it, whatever the line
//! matrix holds.
//!
//! **What stands where the entry says nothing.** The root style's cell, but for what the table gives a number: no `a:bevelT` is no bevel (0),
//! no `a:sp3d` no material (0) and an `a:sp3d` that names none the schema's `warmMatte`, no `a:scene3d` no light (0), and a line style with no `vt:sketch`
//! no sketch (0). A name the tables do not list is never made into a number: the root's cell too.
//!
//! **A colour that names `phClr`** (the glow's, the contour's) takes the colour `QuickStyleShadowColor` picks, as the shadow of the same entry does.

use diacraft_doc::{EffectEntry, ThemeColour};

use crate::eval::Evaluator;
use crate::theme_eval::{DIR_PER_DEGREE, Found, Out, Picked, QColour, Sel, length, unsupported, whole};
use crate::theme_names::{Effect, P};
use crate::value::Value;

/// DrawingML's percentages: 100000ths.
const SHARE: f64 = 100_000.0;

/// A whole turn, in 60000ths of a degree.
const TURN: i64 = 21_600_000;

/// `a:bevelT@prst` by number: the first is 1.
const BEVELS: [&str; 12] =
    ["circle", "relaxedInset", "cross", "coolSlant", "angle", "softRound", "convex", "slope", "divot", "riblet", "hardEdge", "artDeco"];

/// `a:sp3d@prstMaterial` by number: the first is 1.
const MATERIALS: [&str; 11] =
    ["matte", "warmMatte", "plastic", "metal", "dkEdge", "softEdge", "flat", "legacyWireframe", "powder", "translucentPowder", "clear"];

/// `a:lightRig@rig` by number: the first is 1.
const LIGHTS: [&str; 15] = [
    "threePt",
    "balanced",
    "soft",
    "harsh",
    "flood",
    "contrasting",
    "morning",
    "sunrise",
    "sunset",
    "chilly",
    "freezing",
    "flat",
    "twoPt",
    "glow",
    "brightRoom",
];

/// The schema's material for an `a:sp3d` that names none: `warmMatte`.
const DEFAULT_MATERIAL: u32 = 2;

/// The number of a sketch's points where the part states none.
const DEFAULT_POINTS: u32 = 5;

/// The place of `name` in `table`, counting from 1.
fn number_of(table: &[&str], name: &str) -> Option<u32> {
    table.iter().position(|n| *n == name).and_then(|at| u32::try_from(at).ok()).map(|at| at + 1)
}

/// A percentage of DrawingML as a share, held to 0 to 1.
fn share(n: i64) -> Value {
    Value::num((n as f64 / SHARE).clamp(0.0, 1.0))
}

impl<'d> Evaluator<'d, '_> {
    /// What the theme gives for the effect cell `effect`, whose property is `p` (for the root's cell).
    pub(crate) fn effect_property(&mut self, sel: &Sel<'d>, p: P, effect: Effect) -> Out<Value> {
        if matches!(
            effect,
            Effect::SketchAmount | Effect::SketchEnabled | Effect::SketchFillChange | Effect::SketchLineChange | Effect::SketchLineWeight
        ) {
            return self.sketch_property(sel, p, effect);
        }
        let entry: &EffectEntry = match self.effect_entry(sel)? {
            Found::Root => return self.fallback(p, true),
            Found::Past => return self.fallback(p, false),
            Found::Entry(e, _) => e,
        };
        let (glow, reflection, solid) = (entry.glow.as_deref(), entry.reflection.as_deref(), entry.sp3d.as_deref());
        let bevel = solid.and_then(|s| s.bevel_top.as_ref());
        let light = entry.scene3d.as_deref().map(|s| &s.light_rig);
        let value = match effect {
            Effect::GlowSize => glow.map(|g| length(g.radius_emu)),
            Effect::GlowColour | Effect::GlowTrans => return self.entry_colour(sel, p, glow.map(|g| &g.colour), effect == Effect::GlowTrans),
            Effect::SoftEdges => entry.soft_edge_emu.map(length),
            Effect::ReflectionBlur => reflection.map(|r| length(r.blur_emu)),
            Effect::ReflectionDist => reflection.map(|r| length(r.dist_emu)),
            // The reader gives each attribute DrawingML's default where the part states none: `endPos` and `stA` 100000.
            Effect::ReflectionSize => reflection.map(|r| share(r.end_pos)),
            Effect::ReflectionTrans => reflection.map(|r| share(SHARE as i64 - r.start_alpha.clamp(0, SHARE as i64))),
            Effect::BevelTopType => match bevel {
                Some(b) => number_of(&BEVELS, &b.preset).map(whole),
                None => Some(whole(0)),
            },
            Effect::BevelTopWidth => bevel.map(|b| length(b.width_emu)),
            Effect::BevelTopHeight => bevel.map(|b| length(b.height_emu)),
            Effect::BevelContourSize => solid.map(|s| length(s.contour_width_emu.unwrap_or(0))),
            Effect::BevelContourColour => return self.entry_colour(sel, p, solid.and_then(|s| s.contour_colour.as_ref()), false),
            Effect::BevelMaterial => match solid {
                Some(s) => s.material.as_deref().map_or(Some(DEFAULT_MATERIAL), |m| number_of(&MATERIALS, m)).map(whole),
                None => Some(whole(0)),
            },
            Effect::BevelLightingType => match light {
                Some(rig) => number_of(&LIGHTS, &rig.rig).map(whole),
                None => Some(whole(0)),
            },
            // Degrees, with no unit: what the cell's `V` holds.
            Effect::BevelLightingAngle => light.and_then(|rig| rig.rotation).map(|turn| Value::num((turn.rev % TURN) as f64 / DIR_PER_DEGREE)),
            Effect::SketchAmount | Effect::SketchEnabled | Effect::SketchFillChange | Effect::SketchLineChange | Effect::SketchLineWeight => {
                return Err(unsupported());
            }
        };
        value.map_or_else(|| self.fallback(p, true), Ok)
    }

    /// A colour of the entry, or with `transparency` what its alpha leaves; the root's cell where the entry has none.
    fn entry_colour(&mut self, sel: &Sel<'d>, p: P, colour: Option<&ThemeColour>, transparency: bool) -> Out<Value> {
        let Some(colour) = colour else { return self.fallback(p, true) };
        let (rgb, alpha) = self.resolve(sel, colour, QColour::Shadow)?;
        Ok(if transparency { Self::transparency(alpha) } else { Value::Color(rgb) })
    }

    /// A sketch cell: on where the line style of the effect matrix's number holds a `vt:sketch`.
    fn sketch_property(&mut self, sel: &Sel<'d>, p: P, effect: Effect) -> Out<Value> {
        let n = match self.matrix_number(sel, "QuickStyleEffectsMatrix", |v| v.effect_idx, false)? {
            Picked::Root => return self.fallback(p, true),
            Picked::Past => {
                self.note_fallback(true);
                return self.fallback(p, false);
            }
            Picked::Number(n) => n,
        };
        // The entry numbered `n` is at position `n + 1` counting from 1. A part with no such position has no sketch there.
        let list = sel.lists.entries.line_ex_for(sel.connector);
        let sketch = match list.get(n) {
            None => {
                self.note_fallback(!list.is_empty());
                None
            }
            Some(None) => return Err(unsupported()),
            Some(Some(ex)) => ex.sketch,
        };
        let Some(sketch) = sketch else {
            return if effect == Effect::SketchEnabled { Ok(whole(0)) } else { self.fallback(p, true) };
        };
        let value = match effect {
            Effect::SketchEnabled => Some(whole(1)),
            Effect::SketchAmount => Some(whole(sketch.points.unwrap_or(DEFAULT_POINTS))),
            Effect::SketchLineChange => sketch.line_amp.map(share),
            Effect::SketchFillChange => sketch.fill_amp.map(share),
            Effect::SketchLineWeight => sketch.line_weight_emu.map(length),
            _ => return Err(unsupported()),
        };
        value.map_or_else(|| self.fallback(p, true), Ok)
    }
}
